//! Ports of programs LocDev doesn't run, served at a `.test` address
//! (`locdev forward`, Tools → Local ports). The names live in
//! `config/forwards.toml`; what is open is read from the system, and from
//! Docker's client when it's here. Nothing is started or stopped. While an
//! app is open, a web server that appears is offered an address: a port that
//! stays open gets a `HEAD /`, to tell a web server from anything else.

use std::collections::{HashMap, HashSet};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use locdev_core::forward::{Forward, ForwardStatus, ForwardView, OpenPort, looks_web};
use locdev_core::protocol::{Request, Response};
use locdev_core::{AppError, ErrorCode, project_name, slugify};
use locdev_platform::ports::{self, Listener};
use locdev_proxy::{Route, Routes};
use serde::{Deserialize, Serialize};
use tracing::info;

use super::{Daemon, validate_port};
use crate::fsutil::write_atomic;

const FORMAT: u32 = 1;
/// How often open ports are looked at, while an app is.
const LOOK: Duration = Duration::from_secs(3);
/// An app asks for the status every few seconds; without one, nobody would
/// see an offer.
const APP_GONE: Duration = Duration::from_secs(30);
/// Tries before a port that doesn't answer HTTP is left alone (a container
/// opens its port before the server inside is ready).
const TRIES: u8 = 8;
/// The system hands out ports from here on by itself: test runs and helpers.
const TEMPORARY: u16 = 32768;

#[derive(Clone, Serialize, Deserialize)]
struct ForwardFile {
    version: u32,
    #[serde(default = "yes")]
    ask: bool,
    /// What the user doesn't want to be asked about (see `Found::key`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    never: Vec<String>,
    #[serde(default, rename = "forward")]
    forwards: Vec<Forward>,
}

fn yes() -> bool {
    true
}

pub struct ForwardState {
    file: PathBuf,
    /// `forwards` by name.
    saved: Mutex<ForwardFile>,
    /// Web servers that appeared, with their keys.
    found: Mutex<Vec<Found>>,
    /// Keys skipped until the daemon restarts.
    later: Mutex<HashSet<String>>,
    /// When an app last asked for the status.
    looked: Mutex<Option<Instant>>,
}

/// An open port, and what it stays known by when its program restarts.
#[derive(Debug, Clone)]
struct Found {
    open: OpenPort,
    /// `None` for what is never offered: system services, apps, LocDev's
    /// sites started by hand.
    key: Option<String>,
    /// LocDev itself, one of its sites or services.
    ours: bool,
}

impl ForwardState {
    pub fn load(file: PathBuf, routes: &Routes) -> Result<Self, AppError> {
        let config =
            |e: String| AppError::new(ErrorCode::Config, format!("{}: {e}", file.display()));
        let saved = match std::fs::read_to_string(&file) {
            Ok(raw) => {
                let parsed: ForwardFile =
                    toml::from_str(&raw).map_err(|e| config(e.to_string()))?;
                if parsed.version > FORMAT {
                    return Err(config(format!(
                        "written by a newer LocDev (format {})",
                        parsed.version
                    )));
                }
                parsed
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => ForwardFile {
                version: FORMAT,
                ask: true,
                never: Vec::new(),
                forwards: Vec::new(),
            },
            Err(e) => return Err(e.into()),
        };
        publish(routes, &saved.forwards);
        Ok(Self {
            file,
            saved: Mutex::new(saved),
            found: Mutex::default(),
            later: Mutex::default(),
            looked: Mutex::default(),
        })
    }

    pub fn port_of(&self, name: &str) -> Option<u16> {
        let saved = self.saved.lock().unwrap();
        let forward = saved.forwards.iter().find(|f| f.name == name);
        forward.map(|f| f.port)
    }

    /// What to ask the user about now. Being asked is also what keeps the
    /// ports watched.
    pub fn offers(&self) -> Vec<OpenPort> {
        *self.looked.lock().unwrap() = Some(Instant::now());
        let saved = self.saved.lock().unwrap();
        if !saved.ask {
            return Vec::new();
        }
        let later = self.later.lock().unwrap();
        let found = self.found.lock().unwrap();
        found
            .iter()
            .filter(|f| {
                let skipped = |key: &String| later.contains(key) || saved.never.contains(key);
                !f.key.as_ref().is_none_or(skipped)
                    && !saved.forwards.iter().any(|s| s.port == f.open.port)
            })
            .map(|f| f.open.clone())
            .collect()
    }

    /// Whether an app is there to show an offer.
    fn watched(&self) -> bool {
        let looked = *self.looked.lock().unwrap();
        self.saved.lock().unwrap().ask && looked.is_some_and(|at| at.elapsed() < APP_GONE)
    }

    /// Saves and publishes what `change` makes of the current file.
    fn update(
        &self,
        routes: &Routes,
        change: impl FnOnce(&mut ForwardFile),
    ) -> Result<(), AppError> {
        let mut saved = self.saved.lock().unwrap();
        let mut next = saved.clone();
        change(&mut next);
        next.version = FORMAT;
        next.forwards.sort_by(|a, b| a.name.cmp(&b.name));
        let raw = toml::to_string_pretty(&next).map_err(|e| AppError::internal(e.to_string()))?;
        write_atomic(&self.file, raw.as_bytes())?;
        publish(routes, &next.forwards);
        *saved = next;
        Ok(())
    }
}

fn publish(routes: &Routes, list: &[Forward]) {
    routes.set_forwards(list.iter().map(|f| Route::outside(&f.name, f.port)));
}

impl Daemon {
    pub(super) async fn forward_request(&self, request: Request) -> Result<Response, AppError> {
        match request {
            Request::ForwardSet { port, name } => self.forward_set(port, name).await?,
            Request::ForwardRemove { name } => {
                if self.forwards.port_of(&name).is_none() {
                    return Err(AppError::not_found(format!(
                        "no port is served as '{name}'"
                    )));
                }
                self.forwards.update(&self.routes, |file| {
                    file.forwards.retain(|f| f.name != name)
                })?;
                info!(name, "forward removed");
            }
            Request::ForwardSkip { port, forever } => self.forward_skip(port, forever).await?,
            Request::ForwardAsk { enabled } => {
                self.forwards.update(&self.routes, |file| {
                    file.ask = enabled;
                    if enabled {
                        file.never.clear();
                    }
                })?;
                if enabled {
                    self.forwards.later.lock().unwrap().clear();
                }
            }
            _ => {}
        }
        Ok(Response::Forwards(self.forward_status().await))
    }

    async fn forward_skip(&self, port: u16, forever: bool) -> Result<(), AppError> {
        // From the offer when there is one: the program may have stopped
        // while the question was on screen.
        let offered = {
            let found = self.forwards.found.lock().unwrap();
            found.iter().find(|f| f.open.port == port).cloned()
        };
        let found = match offered {
            Some(found) => Some(found),
            None => self
                .open_ports()
                .await
                .into_iter()
                .find(|f| f.open.port == port),
        };
        let Some(key) = found.and_then(|f| f.key) else {
            return Ok(());
        };
        if forever {
            self.forwards.update(&self.routes, |file| {
                if !file.never.contains(&key) {
                    file.never.push(key);
                }
            })
        } else {
            self.forwards.later.lock().unwrap().insert(key);
            Ok(())
        }
    }

    /// Finds the web servers that appear outside LocDev, for the app to offer
    /// them an address.
    pub async fn watch_ports(self: Arc<Self>) {
        /// What is known of a port while it stays open.
        #[derive(Clone, Copy)]
        enum Port {
            Unsure(u8),
            Web,
            Other,
        }
        let mut every = tokio::time::interval(LOOK);
        every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut known: HashMap<(u16, String), Port> = HashMap::new();
        loop {
            every.tick().await;
            if !self.forwards.watched() {
                continue;
            }
            let mut open = self.open_ports().await;
            open.retain(|f| f.open.web && f.open.port < TEMPORARY);
            let mut now = HashMap::new();
            let mut web = Vec::new();
            for found in open {
                let Some(key) = found.key.clone().filter(|_| !found.ours) else {
                    continue;
                };
                let id = (found.open.port, key);
                let state = match known.get(&id) {
                    // One that is gone by the next look isn't worth a question.
                    None => Port::Unsure(0),
                    Some(Port::Unsure(tries)) => match speaks_http(found.open.port).await {
                        Some(true) => Port::Web,
                        Some(false) => Port::Other,
                        None if *tries + 1 >= TRIES => Port::Other,
                        None => Port::Unsure(tries + 1),
                    },
                    Some(state) => *state,
                };
                now.insert(id, state);
                if matches!(state, Port::Web) {
                    web.push(found);
                }
            }
            known = now;
            *self.forwards.found.lock().unwrap() = web;
        }
    }

    async fn forward_set(&self, port: u16, name: Option<String>) -> Result<(), AppError> {
        validate_port(port)?;
        if self.routes.is_own_port(port) {
            return Err(AppError::invalid(format!(
                "port {port} is LocDev's own proxy"
            )));
        }
        let name = match name {
            Some(name) => project_name(&name)?,
            None => {
                let status = self.forward_status().await;
                if status.forwards.iter().any(|f| f.forward.port == port) {
                    return Ok(());
                }
                match status.open.into_iter().find(|o| o.port == port) {
                    Some(open) => open.suggested,
                    None => self.free_forward_name(&format!("port-{port}"), port).await,
                }
            }
        };
        if name.bytes().all(|b| b.is_ascii_digit()) {
            return Err(AppError::invalid(
                "a name made only of digits stands for that port; use at least one letter",
            ));
        }
        // Held until the forward is in: a site can't take the name meanwhile.
        let registry = self.registry.lock().await;
        if registry.get(&name).is_ok() {
            return Err(AppError::new(
                ErrorCode::AlreadyExists,
                format!("a project named '{name}' already exists"),
            ));
        }
        self.forwards.update(&self.routes, |file| {
            file.forwards.retain(|f| f.name != name);
            file.forwards.push(Forward {
                name: name.clone(),
                port,
            });
        })?;
        info!(name, port, "port forwarded");
        Ok(())
    }

    async fn free_forward_name(&self, wanted: &str, port: u16) -> String {
        let registry = self.registry.lock().await;
        self.unused_name(wanted, port, |n| registry.get(n).is_ok())
    }

    fn unused_name(&self, wanted: &str, port: u16, site: impl Fn(&str) -> bool) -> String {
        let taken = |name: &str| site(name) || self.forwards.port_of(name).is_some();
        // A folder called `2024` isn't a name: it would read as a port.
        let wanted = match wanted.bytes().any(|b| b.is_ascii_alphabetic()) {
            true => slugify(wanted),
            false => format!("port-{port}"),
        };
        if !taken(&wanted) {
            return wanted;
        }
        with_port(&wanted, port)
    }

    async fn forward_status(&self) -> ForwardStatus {
        let found = self.open_ports().await;
        let saved = self.forwards.saved.lock().unwrap().clone();
        let forwards = saved.forwards.into_iter().map(|forward| {
            let open = found.iter().find(|f| f.open.port == forward.port);
            let (url, https_url) = self.urls(&forward.name);
            ForwardView {
                domain: format!("{}.{}", forward.name, self.suffix()),
                url,
                https_url,
                listening: open.is_some(),
                source: open.and_then(|f| f.open.container.clone().or(f.open.process.clone())),
                forward,
            }
        });
        ForwardStatus {
            forwards: forwards.collect(),
            open: found
                .into_iter()
                .filter(|f| !f.ours)
                .map(|f| f.open)
                .collect(),
            ask: saved.ask,
            skipped: saved.never.len(),
        }
    }

    /// What listens on this computer, LocDev's own ports marked.
    async fn open_ports(&self) -> Vec<Found> {
        let (listeners, containers) =
            tokio::join!(tokio::task::spawn_blocking(ports::listeners), containers());
        let listeners = listeners.unwrap_or_default();
        let mut open: HashMap<u16, (Option<Listener>, Option<&Container>)> = HashMap::new();
        for listener in listeners {
            let port = listener.port;
            open.entry(port).or_default().0 = Some(listener);
        }
        // Without its userland proxy Docker publishes a port with firewall
        // rules only: nothing shows up as listening.
        for container in &containers {
            for port in &container.ports {
                open.entry(*port).or_default().1 = Some(container);
            }
        }

        let registry = self.registry.lock().await;
        let ours: Vec<u16> = registry
            .ports_in_use()
            .chain(
                registry
                    .all()
                    .iter()
                    .flat_map(|p| p.processes.values().filter_map(|p| p.port)),
            )
            .chain(self.services.list().iter().map(|i| i.port))
            .collect();
        let home = user_home();
        let mut ports: Vec<Found> = open
            .into_iter()
            .map(|(port, (listener, container))| {
                let own_process = listener
                    .as_ref()
                    .is_some_and(|l| l.pid == Some(std::process::id()));
                let process = listener.as_ref().and_then(|l| l.name.clone());
                // Linux says `shop (deleted)` for a folder that is gone.
                let cwd = listener.and_then(|l| l.cwd).filter(|cwd| cwd.is_dir());
                let folder = cwd
                    .as_ref()
                    .and_then(|cwd| project_folder(cwd, &self.paths.home, home.as_deref()));
                let site = cwd
                    .as_ref()
                    .is_some_and(|cwd| registry.all().iter().any(|p| cwd.starts_with(&p.path)));
                let key = match (container, &folder, &cwd) {
                    (Some(container), ..) => Some(container.key(port)),
                    (None, Some(_), Some(cwd)) if !site => {
                        Some(format!("folder:{}:{port}", cwd.display()))
                    }
                    _ => None,
                };
                let wanted = match (container, folder) {
                    (Some(container), _) => container.suggested(&containers),
                    (None, Some(folder)) => folder,
                    (None, None) => format!("port-{port}"),
                };
                let source = container
                    .map(|c| c.image.clone())
                    .or_else(|| process.clone());
                let open = OpenPort {
                    port,
                    suggested: self.unused_name(&wanted, port, |n| registry.get(n).is_ok()),
                    url: self
                        .routes
                        .named_port(&port.to_string())
                        .and_then(|_| self.urls(&port.to_string()).0),
                    web: looks_web(port, source.as_deref()),
                    process,
                    container: container.map(|c| c.name.clone()),
                    image: container.map(|c| c.image.clone()),
                };
                Found {
                    open,
                    key,
                    ours: container.is_none() && (own_process || ours.contains(&port)),
                }
            })
            .collect();
        ports.sort_by_key(|f| (!f.open.web, f.open.container.is_none(), f.open.port));
        distinct_names(ports.iter_mut().filter(|f| !f.ours).map(|f| &mut f.open));
        ports
    }
}

/// `name-8001`, for a name another port has.
fn with_port(name: &str, port: u16) -> String {
    slugify(&format!("{}-{port}", &name[..name.len().min(57)]))
}

/// Two servers of one folder, or two ports of one container, want the same
/// name. The first keeps it: giving it to both would leave only the last one.
fn distinct_names<'a>(ports: impl Iterator<Item = &'a mut OpenPort>) {
    let mut given = HashSet::new();
    for open in ports {
        if given.contains(&open.suggested) {
            open.suggested = with_port(&open.suggested, open.port);
        }
        given.insert(open.suggested.clone());
    }
}

/// Whether a web server for people answers on `port`; `None` when nothing
/// understandable came back yet.
async fn speaks_http(port: u16) -> Option<bool> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let ask = async {
        let mut stream = match tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port)).await {
            Ok(stream) => stream,
            Err(_) => tokio::net::TcpStream::connect((Ipv6Addr::LOCALHOST, port))
                .await
                .ok()?,
        };
        let request =
            format!("HEAD / HTTP/1.1\r\nHost: localhost:{port}\r\nConnection: close\r\n\r\n");
        stream.write_all(request.as_bytes()).await.ok()?;
        let mut head = Vec::new();
        while head.len() < 12 {
            if stream.read_buf(&mut head).await.ok()? == 0 {
                break;
            }
        }
        http_answer(&head)
    };
    tokio::time::timeout(Duration::from_secs(5), ask)
        .await
        .ok()?
}

/// `HTTP/1.1 200`. 400 is what HTTPS-only servers and debuggers say to a
/// plain request, 426 a WebSocket server.
fn http_answer(head: &[u8]) -> Option<bool> {
    let status = head.strip_prefix(b"HTTP/1.")?.get(2..5)?;
    let status: u16 = std::str::from_utf8(status).ok()?.parse().ok()?;
    Some(!matches!(status, 400 | 426))
}

/// Whether something accepts connections on `port`, on either loopback.
pub(super) async fn answers(port: u16) -> bool {
    let connect = async {
        tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port))
            .await
            .is_ok()
            || tokio::net::TcpStream::connect((Ipv6Addr::LOCALHOST, port))
                .await
                .is_ok()
    };
    tokio::time::timeout(Duration::from_millis(800), connect)
        .await
        .unwrap_or(false)
}

pub(super) fn user_home() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

/// The name of the folder a program runs in, when that says something: one
/// below the user's home, and not a hidden or system folder.
fn project_folder(cwd: &Path, locdev: &Path, home: Option<&Path>) -> Option<String> {
    let inside = cwd.strip_prefix(home?).ok()?;
    let hidden = inside
        .components()
        .any(|c| c.as_os_str().to_string_lossy().starts_with('.'));
    let system = ["AppData", "Library", "snap"]
        .iter()
        .any(|dir| inside.starts_with(dir));
    if hidden || system || cwd.starts_with(locdev) {
        return None;
    }
    let name = inside.file_name()?.to_string_lossy().into_owned();
    (!slugify(&name).is_empty()).then_some(name)
}

/// A running container that publishes ports.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Container {
    name: String,
    image: String,
    project: String,
    service: String,
    ports: Vec<u16>,
}

impl Container {
    /// The same after the container is created again: `docker run` makes up
    /// a new name every time.
    fn key(&self, port: u16) -> String {
        match self.project.is_empty() {
            true => format!("image:{}:{port}", self.image),
            false => format!("compose:{}/{}:{port}", self.project, self.service),
        }
    }

    /// The Compose project alone when this is its only web server
    /// (`shop`), else with the service (`shop-admin`).
    fn suggested(&self, all: &[Container]) -> String {
        if self.project.is_empty() {
            return self.name.clone();
        }
        let web = |c: &&Container| {
            c.project == self.project && c.ports.iter().any(|p| looks_web(*p, Some(&c.image)))
        };
        let alone = all.iter().filter(web).count() == 1 && web(&self);
        match alone {
            true => self.project.clone(),
            false => format!("{}-{}", self.project, self.service),
        }
    }
}

const DOCKER_FORMAT: &str = "{{.Names}}\t{{.Image}}\t{{.Ports}}\t{{.Label \"com.docker.compose.project\"}}\t{{.Label \"com.docker.compose.service\"}}";

/// Empty without Docker, while it's stopped, or when it takes too long.
async fn containers() -> Vec<Container> {
    let Some(docker) = docker() else {
        return Vec::new();
    };
    let output = tokio::process::Command::from(locdev_core::process::command(docker))
        .args(["ps", "--no-trunc", "--format", DOCKER_FORMAT])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true)
        .output();
    match tokio::time::timeout(Duration::from_secs(3), output).await {
        Ok(Ok(output)) if output.status.success() => {
            parse_containers(&String::from_utf8_lossy(&output.stdout))
        }
        _ => Vec::new(),
    }
}

/// On PATH, or where Docker Desktop and Homebrew put it: a daemon started at
/// login on macOS has a short PATH.
fn docker() -> Option<PathBuf> {
    let path = std::env::var("PATH").unwrap_or_default();
    locdev_scaffold::tools::find("docker", &path).or_else(|| {
        ["/usr/local/bin/docker", "/opt/homebrew/bin/docker"]
            .iter()
            .map(PathBuf::from)
            .chain(user_home().map(|home| home.join(".docker/bin/docker")))
            .find(|p| p.is_file())
    })
}

fn parse_containers(text: &str) -> Vec<Container> {
    text.lines()
        .filter_map(|line| {
            let mut fields = line.split('\t').map(|f| f.trim().to_string());
            let container = Container {
                name: fields.next()?,
                image: fields.next()?,
                ports: published(&fields.next()?),
                project: fields.next().unwrap_or_default(),
                service: fields.next().unwrap_or_default(),
            };
            (!container.ports.is_empty()).then_some(container)
        })
        .collect()
}

/// The TCP ports of `0.0.0.0:8001->80/tcp, [::]:8001->80/tcp, 443/tcp`, and
/// of ranges (`127.0.0.1:9000-9002->9000-9002/tcp`), open on this computer's
/// loopback.
fn published(raw: &str) -> Vec<u16> {
    let mut ports: Vec<u16> = raw
        .split(',')
        .filter_map(|entry| {
            let (outside, inside) = entry.trim().split_once("->")?;
            let (address, range) = outside.rsplit_once(':')?;
            let address = address.trim_matches(['[', ']']);
            let local = address
                .parse::<std::net::IpAddr>()
                .is_ok_and(|ip| ip.is_unspecified() || ip.is_loopback());
            if !inside.ends_with("/tcp") || !local {
                return None;
            }
            let (from, to) = range.split_once('-').unwrap_or((range, range));
            Some(from.parse().ok()?..=to.parse().ok()?)
        })
        .flatten()
        .collect();
    ports.sort_unstable();
    ports.dedup();
    ports
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_docker_publishes() {
        assert_eq!(
            published("0.0.0.0:8001->80/tcp, [::]:8001->80/tcp, 443/tcp, 0.0.0.0:53->53/udp"),
            [8001]
        );
        assert_eq!(
            published("127.0.0.1:9000-9002->9000-9002/tcp, :::7000->7000/tcp"),
            [7000, 9000, 9001, 9002]
        );
        assert!(published("192.168.0.7:8001->80/tcp").is_empty());
        assert!(published("").is_empty());
    }

    #[test]
    fn names_containers_after_their_project() {
        let all = parse_containers(
            "shop-web-1\tnginx:alpine\t0.0.0.0:8001->80/tcp\tshop\tweb\n\
             shop-db-1\tpostgres:17\t0.0.0.0:5433->5432/tcp\tshop\tdb\n\
             shop-cache-1\tredis\t6379/tcp\tshop\tcache\n\
             crm-api-1\tcrm\t0.0.0.0:8010->80/tcp\tcrm\tapi\n\
             crm-admin-1\tcrm\t0.0.0.0:8011->80/tcp\tcrm\tadmin\n\
             eager_curie\thttpd\t0.0.0.0:8080->80/tcp\t\t\n",
        );
        let names: Vec<String> = all.iter().map(|c| c.suggested(&all)).collect();
        assert_eq!(
            names,
            ["shop", "shop-db", "crm-api", "crm-admin", "eager_curie"]
        );
    }

    #[test]
    fn servers_of_one_project_get_different_names() {
        let open = |port, name: &str| OpenPort {
            port,
            suggested: name.into(),
            url: None,
            web: true,
            process: None,
            container: None,
            image: None,
        };
        let long = "a".repeat(63);
        let mut ports = [
            open(5173, "shop"),
            open(5174, "shop"),
            open(8001, "crm"),
            open(9001, &long),
            open(9002, &long),
        ];
        distinct_names(ports.iter_mut());
        let names = ports.map(|p| p.suggested);
        assert_eq!(names[..3], ["shop", "shop-5174", "crm"]);
        assert_eq!(names[3], long);
        assert_eq!(names[4], format!("{}-9002", "a".repeat(57)));
    }

    #[test]
    fn tells_web_servers_apart() {
        assert_eq!(http_answer(b"HTTP/1.1 200 OK\r\n"), Some(true));
        assert_eq!(http_answer(b"HTTP/1.0 404 "), Some(true));
        assert_eq!(http_answer(b"HTTP/1.1 400 Bad"), Some(false));
        assert_eq!(http_answer(b"HTTP/1.1 426 Upg"), Some(false));
        assert_eq!(http_answer(b"-ERR unknown"), None);
        assert_eq!(http_answer(b""), None);
    }

    #[test]
    fn only_project_folders_name_a_port() {
        let home = Path::new("/home/ana");
        let locdev = Path::new("/home/ana/LocDev");
        let name = |cwd: &str| project_folder(Path::new(cwd), locdev, Some(home));
        assert_eq!(name("/home/ana/code/shop").as_deref(), Some("shop"));
        for cwd in [
            "/",
            "/usr/lib/x",
            "/home/ana",
            "/home/ana/.config/app",
            "/home/ana/snap/spotify/82",
        ] {
            assert_eq!(name(cwd), None, "{cwd}");
        }
    }
}
