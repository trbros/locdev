//! Ports of programs LocDev doesn't run, served at a `.test` address
//! (`locdev forward`, Tools → Local ports). The names live in
//! `config/forwards.toml`; what is open is read from the system, and from
//! Docker's client when it's here. Nothing is started, stopped or asked of
//! the programs themselves.

use std::collections::HashMap;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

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

#[derive(Serialize, Deserialize)]
struct ForwardFile {
    version: u32,
    #[serde(default, rename = "forward")]
    forwards: Vec<Forward>,
}

pub struct ForwardState {
    file: PathBuf,
    /// By name.
    list: Mutex<Vec<Forward>>,
}

impl ForwardState {
    pub fn load(file: PathBuf, routes: &Routes) -> Result<Self, AppError> {
        let config =
            |e: String| AppError::new(ErrorCode::Config, format!("{}: {e}", file.display()));
        let list = match std::fs::read_to_string(&file) {
            Ok(raw) => {
                let parsed: ForwardFile =
                    toml::from_str(&raw).map_err(|e| config(e.to_string()))?;
                if parsed.version > FORMAT {
                    return Err(config(format!(
                        "written by a newer LocDev (format {})",
                        parsed.version
                    )));
                }
                parsed.forwards
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(e.into()),
        };
        publish(routes, &list);
        Ok(Self {
            file,
            list: Mutex::new(list),
        })
    }

    pub fn port_of(&self, name: &str) -> Option<u16> {
        let list = self.list.lock().unwrap();
        list.iter().find(|f| f.name == name).map(|f| f.port)
    }

    /// Saves and publishes the list `change` makes of the current one.
    fn update(
        &self,
        routes: &Routes,
        change: impl FnOnce(&mut Vec<Forward>),
    ) -> Result<(), AppError> {
        let mut list = self.list.lock().unwrap();
        let mut next = list.clone();
        change(&mut next);
        next.sort_by(|a, b| a.name.cmp(&b.name));
        let raw = toml::to_string_pretty(&ForwardFile {
            version: FORMAT,
            forwards: next.clone(),
        })
        .map_err(|e| AppError::internal(e.to_string()))?;
        write_atomic(&self.file, raw.as_bytes())?;
        publish(routes, &next);
        *list = next;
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
                self.forwards
                    .update(&self.routes, |list| list.retain(|f| f.name != name))?;
                info!(name, "forward removed");
            }
            _ => {}
        }
        Ok(Response::Forwards(self.forward_status().await))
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
        self.forwards.update(&self.routes, |list| {
            list.retain(|f| f.name != name);
            list.push(Forward {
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
        slugify(&format!("{}-{port}", &wanted[..wanted.len().min(57)]))
    }

    async fn forward_status(&self) -> ForwardStatus {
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

        let forwards: Vec<Forward> = self.forwards.list.lock().unwrap().clone();
        let mut views = Vec::new();
        for forward in forwards {
            let found = open.get(&forward.port);
            let source = found.and_then(|(listener, container)| {
                container
                    .map(|c| c.name.clone())
                    .or_else(|| listener.as_ref()?.name.clone())
            });
            let (url, https_url) = self.urls(&forward.name);
            views.push(ForwardView {
                domain: format!("{}.{}", forward.name, self.suffix()),
                url,
                https_url,
                listening: found.is_some(),
                source,
                forward,
            });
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
        let mut ports: Vec<OpenPort> = open
            .into_iter()
            .filter(|(port, (listener, container))| {
                let own_process = listener
                    .as_ref()
                    .is_some_and(|l| l.pid == Some(std::process::id()));
                container.is_some() || !(own_process || ours.contains(port))
            })
            .map(|(port, (listener, container))| {
                let process = listener.as_ref().and_then(|l| l.name.clone());
                let folder = listener
                    .and_then(|l| l.cwd)
                    .and_then(|cwd| project_folder(&cwd, &self.paths.home, user_home().as_deref()));
                let wanted = match (container, folder) {
                    (Some(container), _) => container.suggested(&containers),
                    (None, Some(folder)) => folder,
                    (None, None) => format!("port-{port}"),
                };
                let source = container
                    .map(|c| c.image.clone())
                    .or_else(|| process.clone());
                OpenPort {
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
                }
            })
            .collect();
        ports.sort_by_key(|p| (!p.web, p.container.is_none(), p.port));
        ForwardStatus {
            forwards: views,
            open: ports,
        }
    }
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

fn user_home() -> Option<PathBuf> {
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
