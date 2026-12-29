//! LocDev on the phone. The app connects straight to this computer over the
//! local network: TLS with a certificate it recognizes by its fingerprint
//! (from the QR code), then JSON, one message per line. A device pairs once,
//! with a code that is shown here and works for one device, and gets a key of
//! its own; only the key's hash is kept.
//!
//! The daemon sends what the app shows (sites, services, output, mail,
//! traffic) and again whatever changed; the app asks for the rest with the
//! same requests the CLI uses, as far as its access goes.

use std::collections::{BTreeMap, HashMap};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::future::BoxFuture;
use locdev_core::lan::LanAddress;
use locdev_core::mobile::{MobileDevice, MobilePairing, MobileStatus, PORT};
use locdev_core::model::{
    LogLevel, LogLine, ProcessInfo, ProcessRole, ProcessState, ProjectView, RuntimeKind, now_ms,
};
use locdev_core::observe::{EventFilter, EventSeverity, EventSource};
use locdev_core::protocol::{Request, Response};
use locdev_core::tunnel::TunnelState;
use locdev_core::{AppError, ErrorCode};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Notify, Semaphore, mpsc};
use tokio::time::timeout;
use tokio_rustls::TlsAcceptor;
use tokio_util::sync::CancellationToken;
use tracing::{debug, info, warn};

use super::Daemon;
use super::services::svc_id;
use crate::fsutil::write_atomic;

const CODE_MS: u64 = 5 * 60 * 1000;
/// Wrong codes before the one on offer stops working.
const ATTEMPTS: u32 = 5;
/// Before the device proves itself, and after.
const HELLO_BYTES: usize = 4 * 1024;
const FRAME_BYTES: usize = 8 * 1024 * 1024;
/// Who types the code compares the fingerprint first.
const HELLO_WAIT: Duration = Duration::from_secs(60);
/// Two missed pings and the device is gone.
const SILENCE: Duration = Duration::from_secs(25);
const PING: Duration = Duration::from_secs(3);
/// What nothing announces (mail, shares) is looked at this often.
const REFRESH: Duration = Duration::from_millis(1000);
/// Changes this close together go in one message.
const GATHER: Duration = Duration::from_millis(40);
/// Between two looks at everything, however much is going on.
const REST: Duration = Duration::from_millis(120);
/// A terminal's output per message.
const OUTPUT: usize = 128 * 1024;
const LINES: usize = 150;
const LINE_CHARS: usize = 1000;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Paired {
    id: String,
    name: String,
    /// SHA-256 of its key.
    key: String,
    paired_at: u64,
    #[serde(default)]
    last_seen: u64,
    #[serde(default)]
    full: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Saved {
    #[serde(default)]
    enabled: bool,
    #[serde(default, rename = "device")]
    devices: Vec<Paired>,
}

struct Offer {
    code: String,
    expires_at: u64,
    attempts: u32,
    full: bool,
}

struct Running {
    port: u16,
    pin: String,
    stop: CancellationToken,
    /// Holds the port until it ends.
    accepting: tokio::task::JoinHandle<()>,
}

pub struct MobileState {
    dir: PathBuf,
    saved: Mutex<Saved>,
    offer: Mutex<Option<Offer>>,
    running: Mutex<Option<Running>>,
    error: Mutex<Option<String>>,
    /// Open connections: the device and how to end each.
    open: Mutex<Vec<(String, CancellationToken)>>,
    /// Turning on and off, one at a time.
    switching: tokio::sync::Mutex<()>,
}

/// The first message of a connection.
#[derive(Deserialize)]
struct Hello {
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    key: Option<String>,
    #[serde(default)]
    device: String,
}

#[derive(Deserialize)]
struct Ask {
    id: u64,
    request: Value,
}

pub(super) fn sha256(bytes: &[u8]) -> [u8; 32] {
    let digest = ring::digest::digest(&ring::digest::SHA256, bytes);
    digest.as_ref().try_into().expect("SHA-256 has 32 bytes")
}

pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn random<const N: usize>() -> Result<[u8; N], AppError> {
    use ring::rand::SecureRandom;
    let mut bytes = [0; N];
    ring::rand::SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| AppError::internal("the system gave no random numbers"))?;
    Ok(bytes)
}

/// Six digits, each code as likely as any other.
fn new_code() -> Result<String, AppError> {
    loop {
        let n = u32::from_be_bytes(random()?);
        if n < u32::MAX - u32::MAX % 1_000_000 {
            return Ok(format!("{:06}", n % 1_000_000));
        }
    }
}

impl MobileState {
    pub fn load(dir: PathBuf) -> Result<Self, AppError> {
        let path = dir.join("devices.toml");
        let saved = match std::fs::read_to_string(&path) {
            Ok(text) => toml::from_str(&text).map_err(|e| {
                AppError::new(ErrorCode::Config, format!("{}: {e}", path.display()))
            })?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Saved::default(),
            Err(e) => return Err(e.into()),
        };
        Ok(Self {
            dir,
            saved: Mutex::new(saved),
            offer: Mutex::default(),
            running: Mutex::default(),
            error: Mutex::default(),
            open: Mutex::default(),
            switching: Default::default(),
        })
    }

    fn save(&self, saved: &Saved) -> Result<(), AppError> {
        std::fs::create_dir_all(&self.dir)?;
        let text = toml::to_string_pretty(saved).map_err(|e| AppError::internal(e.to_string()))?;
        write_atomic(&self.dir.join("devices.toml"), text.as_bytes())
    }

    fn full(&self, id: &str) -> Option<bool> {
        let saved = self.saved.lock().unwrap();
        saved.devices.iter().find(|d| d.id == id).map(|d| d.full)
    }

    /// The device a code or a key belongs to; a code makes a new one, whose
    /// key is returned once.
    fn admit(&self, hello: &Hello) -> Result<Option<(Paired, Option<String>)>, AppError> {
        let now = now_ms();
        if let Some(key) = &hello.key {
            let key = hex(&sha256(key.as_bytes()));
            let mut saved = self.saved.lock().unwrap();
            let Some(device) = saved.devices.iter_mut().find(|d| d.key == key) else {
                return Ok(None);
            };
            device.last_seen = now;
            let device = device.clone();
            self.save(&saved)?;
            return Ok(Some((device, None)));
        }
        let code = hello.code.as_deref().unwrap_or_default();
        let full = {
            let mut offer = self.offer.lock().unwrap();
            let Some(open) = offer.as_mut().filter(|o| o.expires_at > now) else {
                *offer = None;
                return Ok(None);
            };
            // Hashes, so the time it takes says nothing about the digits.
            if sha256(open.code.as_bytes()) != sha256(code.as_bytes()) {
                open.attempts += 1;
                if open.attempts >= ATTEMPTS {
                    warn!("the pairing code was cancelled after wrong attempts");
                    *offer = None;
                }
                return Ok(None);
            }
            let full = open.full;
            *offer = None;
            full
        };
        let name: String = hello
            .device
            .chars()
            .filter(|c| !c.is_control())
            .take(60)
            .collect();
        let key = hex(&random::<32>()?);
        let device = Paired {
            id: hex(&random::<6>()?),
            name: match name.trim() {
                "" => "Phone".into(),
                name => name.into(),
            },
            key: hex(&sha256(key.as_bytes())),
            paired_at: now,
            last_seen: now,
            full,
        };
        let mut saved = self.saved.lock().unwrap();
        saved.devices.push(device.clone());
        self.save(&saved)?;
        Ok(Some((device, Some(key))))
    }

    /// Its key stops working and its connections end.
    fn remove(&self, id: &str) -> Result<bool, AppError> {
        {
            let mut saved = self.saved.lock().unwrap();
            let before = saved.devices.len();
            saved.devices.retain(|d| d.id != id);
            if saved.devices.len() == before {
                return Ok(false);
            }
            self.save(&saved)?;
        }
        for (device, stop) in self.open.lock().unwrap().iter() {
            if id == device {
                stop.cancel();
            }
        }
        Ok(true)
    }
}

/// What a device without full access may ask: looking, and starting and
/// stopping what is already there.
fn watching(request: &Request) -> bool {
    matches!(
        request,
        Request::Status
            | Request::Versions
            | Request::ListProjects
            | Request::ListProcesses
            | Request::StartProject { .. }
            | Request::StopProject { .. }
            | Request::RestartProject { .. }
            | Request::ProjectLogs { .. }
            | Request::RequestMetrics { .. }
            | Request::ResetRequestMetrics { .. }
            | Request::ControlInstance { .. }
            | Request::InstanceLogs { .. }
            | Request::MailList { .. }
            | Request::MailGet { .. }
            | Request::LanList
            | Request::LanStart { .. }
            | Request::LanStop { .. }
            | Request::ListNotifications { .. }
            | Request::MarkNotifications { .. }
    )
}

/// Decided on the computer only, whatever the access.
fn reserved(request: &Request) -> bool {
    matches!(
        request,
        Request::Shutdown { .. }
            | Request::ClientPresence { .. }
            | Request::SetPassword { .. }
            | Request::SetSecurityOptions { .. }
            | Request::MobileStatus
            | Request::MobileEnable { .. }
            | Request::MobilePair { .. }
            | Request::MobilePairCancel
            | Request::MobileAccess { .. }
            | Request::MobileRemove { .. }
            | Request::MobilePause { .. }
    )
}

fn local(ip: IpAddr) -> bool {
    matches!(ip.to_canonical(), IpAddr::V4(ip) if ip.is_private() || ip.is_loopback())
}

/// One line, without its end; `None` when the connection closed.
async fn frame(
    reader: &mut (impl AsyncBufRead + Unpin),
    max: usize,
) -> std::io::Result<Option<Vec<u8>>> {
    let mut line = Vec::new();
    loop {
        let bytes = reader.fill_buf().await?;
        if bytes.is_empty() {
            return Ok(None);
        }
        let end = bytes.iter().position(|b| *b == b'\n');
        let part = &bytes[..end.unwrap_or(bytes.len())];
        if line.len() + part.len() > max {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        line.extend_from_slice(part);
        let used = part.len() + usize::from(end.is_some());
        reader.consume(used);
        if end.is_some() {
            return Ok(Some(line));
        }
    }
}

fn line(message: &impl Serialize) -> Vec<u8> {
    let mut bytes = serde_json::to_vec(message).unwrap_or_default();
    bytes.push(b'\n');
    bytes
}

impl Daemon {
    pub async fn start_mobile(self: &Arc<Self>) {
        if !self.mobile.saved.lock().unwrap().enabled {
            return;
        }
        let _one = self.mobile.switching.lock().await;
        if let Err(error) = self.mobile_listen().await {
            warn!(%error, "the app on the phone can't connect");
        }
    }

    async fn mobile_listen(&self) -> Result<(), AppError> {
        if self.mobile.running.lock().unwrap().is_some() {
            return Ok(());
        }
        let result = self.mobile_open().await;
        *self.mobile.error.lock().unwrap() = result.as_ref().err().map(|e| e.message.clone());
        result
    }

    async fn mobile_open(&self) -> Result<(), AppError> {
        let daemon = self
            .me
            .get()
            .and_then(|me| me.upgrade())
            .ok_or_else(|| AppError::internal("the daemon isn't up yet"))?;
        let dir = self.mobile.dir.clone();
        let (tls, pin) = super::off_thread(move || {
            locdev_tls::pinned_server(&dir).map_err(|e| AppError::internal(e.to_string()))
        })
        .await?;
        let port = self.config.mobile.port;
        let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port))
            .await
            .map_err(|e| AppError::new(ErrorCode::Io, format!("port {port}: {e}")))?;
        let port = listener.local_addr()?.port();
        let stop = CancellationToken::new();
        let accept = daemon.mobile_accept(listener, TlsAcceptor::from(tls), stop.clone());
        *self.mobile.running.lock().unwrap() = Some(Running {
            port,
            pin,
            stop,
            accepting: tokio::spawn(accept),
        });
        info!(port, "open to the app on the phone");
        Ok(())
    }

    async fn mobile_accept(
        self: Arc<Self>,
        listener: TcpListener,
        tls: TlsAcceptor,
        stop: CancellationToken,
    ) {
        // Connections still proving who they are, in all and per address, so
        // one device can't keep the others out.
        let waiting: Arc<Mutex<HashMap<IpAddr, u32>>> = Arc::default();
        loop {
            let accepted = tokio::select! {
                accepted = listener.accept() => accepted,
                () = stop.cancelled() => return,
            };
            let Ok((stream, peer)) = accepted else {
                tokio::time::sleep(Duration::from_millis(100)).await;
                continue;
            };
            let ip = peer.ip();
            if !local(ip) {
                continue;
            }
            {
                let mut waiting = waiting.lock().unwrap();
                if waiting.len() >= 32 || waiting.get(&ip).is_some_and(|n| *n >= 4) {
                    continue;
                }
                *waiting.entry(ip).or_default() += 1;
            }
            let (daemon, tls, stop, waiting) = (
                self.clone(),
                tls.clone(),
                stop.child_token(),
                waiting.clone(),
            );
            tokio::spawn(async move {
                let greeted = move || {
                    let mut waiting = waiting.lock().unwrap();
                    if let Some(n) = waiting.get_mut(&ip) {
                        *n -= 1;
                        if *n == 0 {
                            waiting.remove(&ip);
                        }
                    }
                };
                daemon
                    .mobile_connection(stream, peer, tls, stop, greeted)
                    .await;
            });
        }
    }

    async fn mobile_connection(
        self: Arc<Self>,
        stream: TcpStream,
        peer: SocketAddr,
        tls: TlsAcceptor,
        stop: CancellationToken,
        greeted: impl FnOnce(),
    ) {
        let hello = async {
            let address = stream.local_addr().ok()?.ip().to_canonical();
            let _ = stream.set_nodelay(true);
            let stream = timeout(Duration::from_secs(10), tls.accept(stream))
                .await
                .ok()?
                .ok()?;
            let (reader, writer) = tokio::io::split(stream);
            let mut reader = BufReader::new(reader);
            let first = timeout(HELLO_WAIT, frame(&mut reader, HELLO_BYTES))
                .await
                .ok()?
                .ok()??;
            let hello: Hello = serde_json::from_slice(&first).ok()?;
            Some((address, reader, writer, hello))
        };
        let hello = tokio::select! {
            hello = hello => hello,
            () = stop.cancelled() => None,
        };
        greeted();
        let Some((address, mut reader, mut writer, hello)) = hello else {
            return;
        };
        let (device, key) = match self.mobile.admit(&hello) {
            Ok(Some(admitted)) => admitted,
            other => {
                if let Err(error) = other {
                    warn!(%error, "device not admitted");
                }
                debug!(%peer, "unknown code or key");
                let _ = timeout(PING, async {
                    writer
                        .write_all(&line(&json!({"error": "invalid"})))
                        .await?;
                    writer.shutdown().await
                })
                .await;
                return;
            }
        };
        let id = device.id.clone();
        {
            let mut open = self.mobile.open.lock().unwrap();
            open.push((id.clone(), stop.clone()));
        }
        // Removed between being admitted and being listed.
        if self.mobile.full(&id).is_none() {
            stop.cancel();
        }
        info!(device = device.name, "the app connected");
        if key.is_some() {
            self.notify(crate::notify::New {
                category: locdev_core::deps::NotificationCategory::Security,
                severity: locdev_core::deps::Severity::Info,
                title: format!("{} was paired with this computer", device.name),
                body: if device.full {
                    "It can start, stop and edit your sites and run commands. Remove it under Settings → Phone."
                } else {
                    "It can see, start and stop your sites. Remove it under Settings → Phone."
                }
                .into(),
                project: None,
                link: None,
                dedup: format!("mobile:{id}"),
            });
        }

        let (out, mut queue) = mpsc::channel::<Vec<u8>>(64);
        let writing = async {
            while let Some(bytes) = queue.recv().await {
                match timeout(SILENCE, writer.write_all(&bytes)).await {
                    Ok(Ok(())) => {}
                    _ => return,
                }
                if queue.is_empty() && writer.flush().await.is_err() {
                    return;
                }
            }
        };
        let changed = Arc::new(Notify::new());
        let feeding = self.mobile_feed(&id, key, address, &out, &changed);
        let reading = async {
            // Answers don't wait for each other; at most this many at a time.
            let slots = Arc::new(Semaphore::new(16));
            let mut following: HashMap<u64, CancellationToken> = HashMap::new();
            while let Ok(Ok(Some(bytes))) = timeout(SILENCE, frame(&mut reader, FRAME_BYTES)).await
            {
                let Ok(message) = serde_json::from_slice::<Value>(&bytes) else {
                    continue;
                };
                // Disconnected by hand on the phone: its key goes too.
                if message["forget"] == true {
                    if let Err(error) = self.mobile.remove(&id) {
                        warn!(%error, "the phone is still paired");
                    }
                    return;
                }
                // A terminal shown on the phone: its output is sent as it
                // comes, until it ends or `unfollow`.
                if let Some(terminal) = message["unfollow"].as_u64() {
                    if let Some(stop) = following.remove(&terminal) {
                        stop.cancel();
                    }
                    continue;
                }
                if let Some(terminal) = message["follow"].as_u64() {
                    if following.len() >= 32 {
                        continue;
                    }
                    let end = stop.child_token();
                    if let Some(before) = following.insert(terminal, end.clone()) {
                        before.cancel();
                    }
                    let from = message["from"].as_u64().unwrap_or(0);
                    let (daemon, id, out) = (self.clone(), id.clone(), out.clone());
                    tokio::spawn(async move {
                        tokio::select! {
                            () = daemon.mobile_follow(&id, terminal, from, &out) => {}
                            () = end.cancelled() => {}
                        }
                    });
                    continue;
                }
                let Ok(ask) = serde_json::from_value::<Ask>(message) else {
                    continue;
                };
                let Ok(slot) = slots.clone().acquire_owned().await else {
                    return;
                };
                let (daemon, out, changed, id) =
                    (self.clone(), out.clone(), changed.clone(), id.clone());
                // On its own: a lost connection doesn't leave work half done.
                tokio::spawn(async move {
                    // Every key typed is one of these; they change nothing
                    // the feed shows.
                    let typing = ask.request["type"]
                        .as_str()
                        .is_some_and(|t| t.starts_with("terminal_"));
                    let response = daemon.mobile_answer(id, ask.request).await;
                    let answer = line(&json!({"id": ask.id, "response": response}));
                    if !typing {
                        changed.notify_one();
                    }
                    let _ = out.send(answer).await;
                    drop(slot);
                });
            }
        };
        tokio::select! {
            () = writing => {}
            () = feeding => {}
            () = reading => {}
            () = stop.cancelled() => {}
        }
        let _ = timeout(Duration::from_secs(1), writer.shutdown()).await;
        stop.cancel();
        self.mobile
            .open
            .lock()
            .unwrap()
            .retain(|(_, open)| !open.is_cancelled());
        let mut saved = self.mobile.saved.lock().unwrap();
        if let Some(device) = saved.devices.iter_mut().find(|d| d.id == id) {
            device.last_seen = now_ms();
            let _ = self.mobile.save(&saved);
        }
    }

    /// Boxed: a request may turn this very server on, and a type can't
    /// contain itself.
    fn mobile_answer(self: Arc<Self>, id: String, request: Value) -> BoxFuture<'static, Response> {
        Box::pin(async move { self.mobile_ask(&id, request).await })
    }

    async fn mobile_ask(&self, id: &str, request: Value) -> Response {
        let request: Request = match serde_json::from_value(request) {
            Ok(request) => request,
            Err(e) => return Response::Error(AppError::invalid(format!("malformed request: {e}"))),
        };
        let full = self.mobile.full(id).unwrap_or(false);
        if reserved(&request) {
            return Response::Error(AppError::invalid("this is changed on the computer only"));
        }
        if !full && !watching(&request) {
            return Response::Error(AppError::invalid(
                "this phone can only watch, start and stop; give it full access in LocDev on the computer, under Settings → Phone",
            ));
        }
        self.handle(request).await
    }

    /// Sends a terminal's output from `from` on as it appears.
    async fn mobile_follow(
        &self,
        id: &str,
        terminal: u64,
        mut from: u64,
        out: &mpsc::Sender<Vec<u8>>,
    ) {
        let Ok(mut moved) = self.terminals.follow(terminal) else {
            let gone = json!({"terminal": {"id": terminal, "running": false, "gone": true}});
            let _ = out.send(line(&gone)).await;
            return;
        };
        // What there is already, even if nothing.
        moved.mark_changed();
        while moved.changed().await.is_ok() {
            loop {
                if !self.mobile.full(id).unwrap_or(false) {
                    return;
                }
                let Ok(read) = self.terminals.read(terminal, from, OUTPUT) else {
                    return;
                };
                let running = read.info.running;
                if read.data.is_empty() && running {
                    break;
                }
                let more = read.next > from;
                from = read.next;
                let message = json!({"terminal": {
                    "id": terminal,
                    "data": read.data,
                    "next": read.next,
                    "truncated": read.truncated,
                    "running": running || more,
                    "code": read.info.code,
                }});
                if out.send(line(&message)).await.is_err() || !(running || more) {
                    return;
                }
            }
        }
    }

    /// Everything the app shows at first, then what changes.
    async fn mobile_feed(
        &self,
        id: &str,
        key: Option<String>,
        address: IpAddr,
        out: &mpsc::Sender<Vec<u8>>,
        changed: &Notify,
    ) {
        let mut feed = Feed::default();
        let mut pulse = self.supervisor.pulse();
        let mut traffic = self.routes.metrics.pulse.subscribe();
        let mut first = feed.next(self, id, address).await;
        first.insert("computer".into(), self.mobile_computer(address).await);
        if let Some(key) = key {
            first.insert("key".into(), key.into());
        }
        if out.send(line(&first)).await.is_err() {
            return;
        }
        let mut pinged = tokio::time::Instant::now();
        let mut looked = pinged;
        loop {
            tokio::select! {
                () = tokio::time::sleep(REFRESH) => {}
                () = changed.notified() => {}
                _ = pulse.changed() => {}
                _ = traffic.changed() => {}
            }
            let rest = REST.saturating_sub(looked.elapsed());
            tokio::time::sleep(rest.max(GATHER)).await;
            looked = tokio::time::Instant::now();
            pulse.mark_unchanged();
            traffic.mark_unchanged();
            let mut message = feed.next(self, id, address).await;
            if message.is_empty() && pinged.elapsed() < PING {
                continue;
            }
            pinged = tokio::time::Instant::now();
            // The app answers each one: that is how each side knows the
            // other is there.
            message.insert("ping".into(), true.into());
            if out.send(line(&message)).await.is_err() {
                return;
            }
        }
    }

    async fn mobile_computer(&self, address: IpAddr) -> Value {
        let name = tokio::task::spawn_blocking(locdev_tls::computer_name)
            .await
            .unwrap_or_default();
        json!({
            "name": name,
            "address": address.to_string(),
            "system": match std::env::consts::OS {
                "macos" => "macOS",
                "windows" => "Windows",
                _ => "Linux",
            },
            "version": format!("LocDev {}", locdev_core::VERSION),
            "architecture": std::env::consts::ARCH,
            "cores": std::thread::available_parallelism().map_or(1, |n| n.get()),
        })
    }

    fn mobile_status(&self) -> MobileStatus {
        let online: Vec<String> = {
            let open = self.mobile.open.lock().unwrap();
            open.iter().map(|(id, _)| id.clone()).collect()
        };
        let running = self.mobile.running.lock().unwrap();
        let port = running.as_ref().map_or(PORT, |r| r.port);
        let mut offer = self.mobile.offer.lock().unwrap();
        if offer.as_ref().is_some_and(|o| o.expires_at <= now_ms()) {
            *offer = None;
        }
        let pairing = running
            .as_ref()
            .zip(offer.as_ref())
            .map(|(running, offer)| MobilePairing {
                code: offer.code.clone(),
                pin: running.pin[..12].into(),
                addresses: super::lan::addresses()
                    .into_iter()
                    .map(|(ip, interface)| {
                        let url = format!("locdev://pair/{ip}/{}/{}", offer.code, running.pin);
                        LanAddress {
                            qr: super::lan::qr(&url),
                            url,
                            interface,
                        }
                    })
                    .collect(),
                expires_at: offer.expires_at,
                full: offer.full,
            });
        let saved = self.mobile.saved.lock().unwrap();
        let mut devices: Vec<MobileDevice> = saved
            .devices
            .iter()
            .map(|d| MobileDevice {
                id: d.id.clone(),
                name: d.name.clone(),
                paired_at: d.paired_at,
                last_seen: d.last_seen,
                online: online.contains(&d.id),
                full: d.full,
            })
            .collect();
        devices.sort_by_key(|d| std::cmp::Reverse((d.online, d.last_seen)));
        MobileStatus {
            enabled: saved.enabled,
            port,
            error: self.mobile.error.lock().unwrap().clone(),
            pairing,
            devices,
        }
    }

    /// Closes the door and every connection; the phones stay paired.
    /// Returns with the port free, to be opened again.
    pub async fn stop_mobile(&self) {
        let running = self.mobile.running.lock().unwrap().take();
        if let Some(running) = running {
            running.stop.cancel();
            let _ = running.accepting.await;
        }
    }

    pub(super) async fn mobile_request(&self, request: Request) -> Result<Response, AppError> {
        let state = &self.mobile;
        match request {
            Request::MobileEnable { enabled } => {
                let _one = state.switching.lock().await;
                if enabled {
                    self.mobile_listen().await?;
                } else {
                    self.stop_mobile().await;
                    *state.offer.lock().unwrap() = None;
                    *state.error.lock().unwrap() = None;
                }
                let mut saved = state.saved.lock().unwrap();
                saved.enabled = enabled;
                state.save(&saved)?;
            }
            Request::MobilePair { full } => {
                if state.running.lock().unwrap().is_none() {
                    return Err(AppError::invalid("turn on access from the phone first"));
                }
                *state.offer.lock().unwrap() = Some(Offer {
                    code: new_code()?,
                    expires_at: now_ms() + CODE_MS,
                    attempts: 0,
                    full,
                });
            }
            Request::MobilePause { paused } => {
                let _one = state.switching.lock().await;
                let enabled = state.saved.lock().unwrap().enabled;
                if paused {
                    self.stop_mobile().await;
                } else if enabled {
                    self.mobile_listen().await?;
                }
            }
            Request::MobilePairCancel => *state.offer.lock().unwrap() = None,
            Request::MobileAccess { id, full } => {
                let mut saved = state.saved.lock().unwrap();
                let device = saved.devices.iter_mut().find(|d| d.id == id);
                device
                    .ok_or_else(|| AppError::not_found(format!("no paired device {id}")))?
                    .full = full;
                state.save(&saved)?;
            }
            Request::MobileRemove { id } => state
                .remove(&id)?
                .then_some(())
                .ok_or_else(|| AppError::not_found(format!("no paired device {id}")))?,
            _ => {}
        }
        Ok(Response::Mobile(self.mobile_status()))
    }
}

/// What a connection was already told.
#[derive(Default)]
struct Feed {
    sent: BTreeMap<&'static str, Value>,
    /// The last line sent of each process.
    lines: HashMap<String, u64>,
    event: Option<u64>,
}

fn state(info: &ProcessInfo) -> &'static str {
    match info.state {
        ProcessState::Running => "running",
        ProcessState::Stopping => "pending",
        ProcessState::Failed => "error",
        ProcessState::Stopped | ProcessState::Exited => "stopped",
    }
}

fn runtime(site: &ProjectView) -> String {
    // Laravel and WordPress sites have Node.js too, for their assets.
    let php = site.runtimes.iter().find(|r| r.kind == RuntimeKind::Php);
    match php.or(site.runtimes.first()) {
        Some(r) => match &r.version {
            Some(v) => format!("{} {}", r.kind.label(), v.version),
            None => r.kind.label().to_string(),
        },
        None => String::new(),
    }
}

impl Feed {
    async fn next(&mut self, daemon: &Daemon, id: &str, address: IpAddr) -> Map<String, Value> {
        let mut now: Vec<(&'static str, Value)> = Vec::new();
        now.push(("full", daemon.mobile.full(id).unwrap_or(false).into()));
        // The e-mails are told apart, below.
        let unread = daemon
            .notifications
            .unread_except(locdev_core::deps::NotificationCategory::Mail);
        now.push(("unread", unread.into()));

        let shares = match daemon.lan_request(Request::LanList).await {
            Ok(Response::LanShares(status)) => status.shares,
            _ => Vec::new(),
        };
        let tunnels = daemon.tunnel_list().await;
        let sites: Vec<ProjectView> = {
            let registry = daemon.registry.lock().await;
            registry.all().iter().map(|p| daemon.view(p)).collect()
        };
        let mut traffic = Map::new();
        let mut processes: Vec<(String, String, bool)> = Vec::new();
        let rows: Vec<Value> = sites
            .iter()
            .map(|site| {
                let name = &site.project.name;
                processes.push((ProcessRole::Main.id(name), name.clone(), false));
                processes.push((ProcessRole::Dev.id(name), name.clone(), false));
                let recent: Vec<Value> = daemon
                    .routes
                    .metrics
                    .snapshot(name)
                    .recent
                    .iter()
                    .take(20)
                    .map(|r| json!({"path": clip(&format!("{} {}", r.method, r.path)), "code": r.status, "ms": r.ms}))
                    .collect();
                if !recent.is_empty() {
                    traffic.insert(name.clone(), recent.into());
                }
                let share = shares.iter().find(|s| s.site == *name);
                let tunnel = tunnels
                    .iter()
                    .find(|t| t.site == *name && t.state == TunnelState::Online);
                json!({
                    "name": name,
                    "domain": site.project.domain,
                    "stack": site.stack.framework,
                    "runtime": runtime(site),
                    "port": site.project.port,
                    "status": state(&site.process),
                    "problem": site.process.message,
                    "command": site.project.command.as_deref().map(|c| match site.project.port {
                        Some(port) => c.replace("{port}", &port.to_string()),
                        None => c.to_string(),
                    }),
                    "lan": share.map(|s| format!("http://{address}:{}", s.port)),
                    "public": tunnel.and_then(|t| t.url.as_deref()),
                })
            })
            .collect();
        now.push(("projects", rows.into()));
        now.push(("traffic", traffic.into()));

        let instances: Vec<_> = {
            let instances = daemon.services.instances.lock().unwrap();
            instances.list.clone()
        };
        let rows: Vec<Value> = instances
            .iter()
            .map(|i| {
                let info = daemon.supervisor.info(&svc_id(&i.name));
                processes.push((svc_id(&i.name), i.name.clone(), true));
                json!({
                    "name": i.name,
                    "stack": if i.kind.is_cache() { "Cache" } else { "Database" },
                    "runtime": format!("{} {}", i.kind.label(), i.version),
                    "port": i.port,
                    "status": state(&info),
                    "problem": info.message,
                })
            })
            .collect();
        now.push(("services", rows.into()));

        let list = Request::MailList {
            site: None,
            query: None,
            unread: false,
            attachments: false,
            limit: Some(30),
        };
        if let Ok(Response::MailList { messages }) = daemon.mail_request(list).await {
            let rows: Vec<Value> = messages
                .iter()
                .map(|m| {
                    json!({
                        "id": m.id,
                        "site": m.site,
                        "from": m.from,
                        "to": m.to.join(", "),
                        "subject": m.subject,
                        "preview": m.preview,
                        "read": m.read,
                    })
                })
                .collect();
            now.push(("mail", rows.into()));
        }

        let mut message = Map::new();
        for (key, value) in now {
            if self.sent.get(key) != Some(&value) {
                message.insert(key.into(), value.clone());
                self.sent.insert(key, value);
            }
        }
        let events = self.events(daemon, &processes).await;
        if !events.is_empty() {
            message.insert("events".into(), events.into());
        }
        message
    }

    /// New output of the sites and services, and the problems that only the
    /// Debug Center sees (log files, failed requests); the oldest first.
    async fn events(
        &mut self,
        daemon: &Daemon,
        processes: &[(String, String, bool)],
    ) -> Vec<Value> {
        let mut events: Vec<(u64, Value)> = Vec::new();
        let mut add = |at: u64, name: &str, service: bool, text: &str, error: bool| {
            if !text.trim().is_empty() {
                let event = json!({
                    "at": at, "name": name, "service": service, "text": clip(text), "error": error,
                });
                events.push((at, event));
            }
        };
        for (id, name, service) in processes {
            let after = self.lines.get(id).copied();
            let lines: Vec<LogLine> = daemon.supervisor.logs(id, after, LINES);
            if let Some(last) = lines.last() {
                self.lines.insert(id.clone(), last.seq);
            }
            for l in &lines {
                add(
                    l.at,
                    name,
                    *service,
                    &l.text,
                    l.level == Some(LogLevel::Error),
                );
            }
        }
        let request = Request::ObserveEvents {
            filter: EventFilter {
                min_severity: Some(EventSeverity::Error),
                after: self.event,
                ..Default::default()
            },
            limit: Some(50),
        };
        if let Ok(Response::ObserveEvents { events, newest }) = daemon.debug_request(request).await
        {
            self.event = Some(newest);
            for e in &events {
                let unseen = matches!(e.source, EventSource::LogFile | EventSource::Proxy);
                if let Some(site) = e.site.as_ref().filter(|_| unseen) {
                    add(e.at, site, false, &e.message, true);
                }
            }
        }
        events.sort_by_key(|(at, _)| *at);
        let extra = events.len().saturating_sub(LINES);
        events.drain(extra..).map(|(_, event)| event).collect()
    }
}

fn clip(text: &str) -> String {
    match text.char_indices().nth(LINE_CHARS) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paired(dir: &tempfile::TempDir) -> MobileState {
        let state = MobileState::load(dir.path().join("mobile")).unwrap();
        *state.offer.lock().unwrap() = Some(Offer {
            code: "123456".into(),
            expires_at: now_ms() + 1000,
            attempts: 0,
            full: true,
        });
        state
    }

    fn hello(code: Option<&str>, key: Option<&str>) -> Hello {
        Hello {
            code: code.map(Into::into),
            key: key.map(Into::into),
            device: "Pixel\n".into(),
        }
    }

    #[test]
    fn a_code_pairs_one_device_and_its_key_lasts() {
        let dir = tempfile::tempdir().unwrap();
        let state = paired(&dir);
        assert!(state.admit(&hello(None, None)).unwrap().is_none());
        let (device, key) = state.admit(&hello(Some("123456"), None)).unwrap().unwrap();
        let key = key.unwrap();
        assert_eq!((device.name.as_str(), device.full), ("Pixel", true));
        assert!(state.admit(&hello(Some("123456"), None)).unwrap().is_none());

        let again = MobileState::load(dir.path().join("mobile")).unwrap();
        let (same, none) = again.admit(&hello(None, Some(&key))).unwrap().unwrap();
        assert_eq!((same.id, none), (device.id, None));
        // What is on disk isn't enough to get in.
        assert!(
            again
                .admit(&hello(None, Some(&device.key)))
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn codes_end_after_wrong_attempts_or_time() {
        let dir = tempfile::tempdir().unwrap();
        let state = paired(&dir);
        for _ in 0..ATTEMPTS {
            assert!(state.admit(&hello(Some("000000"), None)).unwrap().is_none());
        }
        assert!(state.admit(&hello(Some("123456"), None)).unwrap().is_none());

        let state = paired(&dir);
        state.offer.lock().unwrap().as_mut().unwrap().expires_at = now_ms() - 1;
        assert!(state.admit(&hello(Some("123456"), None)).unwrap().is_none());
    }

    #[test]
    fn only_this_network() {
        for (ip, ok) in [
            ("192.168.0.9", true),
            ("::ffff:10.0.0.4", true),
            ("127.0.0.1", true),
            ("8.8.8.8", false),
            ("2001:db8::1", false),
        ] {
            assert_eq!(local(ip.parse().unwrap()), ok, "{ip}");
        }
    }
}
