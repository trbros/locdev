//! Sites on the local network (`locdev lan`, "Open on your phone"). Each
//! shared site gets a port of its own on every address of this computer, and
//! that port reaches this site and nothing else.
//!
//! A phone can't resolve `shop.test`, and apps, frameworks and dev servers
//! only know the site by that name (or by `localhost:<port>`). So the app
//! keeps seeing its own address, and what it answers (redirects, cookies,
//! links in pages, scripts and styles) is translated to the address the
//! phone used, as it streams.

use std::collections::HashMap;
use std::convert::Infallible;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::pin::Pin;
use std::sync::{Arc, Mutex, RwLock};
use std::task::{Context, Poll};
use std::time::{SystemTime, UNIX_EPOCH};

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::body::{Frame, Incoming};
use hyper::header::{self, HeaderMap, HeaderValue};
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::server::conn::auto;
use locdev_core::{TLD, host};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinSet;
use tokio_rustls::TlsConnector;
use tracing::{debug, warn};

use crate::{Body, Failures, Listen, Proxy, Route, Routes, html};

/// What a port on the network leads to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    /// The site's own server.
    Site,
    /// Its asset server (Vite next to Laravel): pages load scripts from it.
    Helper,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Share {
    site: String,
    part: Part,
    /// The port on the network.
    port: u16,
    /// Where requests go instead of the server itself (see `Bridge`).
    bridge: Option<u16>,
}

/// The sites on the network and who opened them.
pub struct Lan {
    routes: Arc<Routes>,
    proxy: Arc<Proxy>,
    shares: RwLock<Vec<Share>>,
    /// Devices seen per site, with the time of their last request.
    devices: Mutex<HashMap<String, HashMap<IpAddr, u64>>>,
}

impl Lan {
    pub fn new(routes: Arc<Routes>, failures: Option<Failures>) -> Arc<Self> {
        Arc::new(Self {
            proxy: Proxy::with_failures(routes.clone(), failures),
            routes,
            shares: RwLock::default(),
            devices: Mutex::default(),
        })
    }

    /// Serves `part` of `site` on `listener` until the task is aborted,
    /// which also closes what is connected.
    pub async fn serve(self: Arc<Self>, listener: TcpListener, site: String, part: Part) {
        let Ok(port) = listener.local_addr().map(|a| a.port()) else {
            return;
        };
        let mut connections = JoinSet::new();
        let mut bridge = None;
        if part == Part::Helper
            && let Ok(near) = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await
        {
            bridge = near.local_addr().ok().map(|a| a.port());
            connections.spawn(Bridge::new(self.routes.clone(), site.clone()).serve(near));
        }
        let share = Share {
            site,
            part,
            port,
            bridge,
        };
        self.shares.write().unwrap().push(share.clone());
        let _leave = Leave(self.clone(), share.clone());
        loop {
            tokio::select! {
                accepted = listener.accept() => match accepted {
                    Ok((stream, peer)) if on_the_network(peer.ip()) => {
                        connections.spawn(self.clone().connection(stream, peer, share.clone()));
                    }
                    Ok((_, peer)) => debug!(%peer, "not on the local network: refused"),
                    Err(error) => {
                        warn!(%error, "network accept failed");
                        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                    }
                },
                Some(_) = connections.join_next() => {}
            }
        }
    }

    /// Devices that opened `site`, the latest first (Unix milliseconds).
    pub fn devices(&self, site: &str) -> Vec<(IpAddr, u64)> {
        let devices = self.devices.lock().unwrap();
        let mut out: Vec<_> = devices
            .get(site)
            .into_iter()
            .flatten()
            .map(|(ip, at)| (*ip, *at))
            .collect();
        out.sort_by_key(|(_, at)| std::cmp::Reverse(*at));
        out
    }

    /// The stream is copied by this task: aborting it cuts everything,
    /// WebSockets included (their copy outlives the HTTP connection).
    async fn connection(self: Arc<Self>, mut stream: TcpStream, peer: SocketAddr, share: Share) {
        let own = stream.local_addr().is_ok_and(|a| a.ip() == peer.ip());
        let (mut near, far) = tokio::io::duplex(64 * 1024);
        let serve = {
            let share = share.clone();
            let lan = self.clone();
            let service = service_fn(move |req| {
                let (lan, share) = (lan.clone(), share.clone());
                async move {
                    if !own {
                        lan.seen(&share.site, peer.ip());
                    }
                    Ok::<_, Infallible>(lan.handle(req, peer, &share).await)
                }
            });
            async move {
                let _ = auto::Builder::new(TokioExecutor::new())
                    .serve_connection_with_upgrades(TokioIo::new(far), service)
                    .await;
            }
        };
        let copy = tokio::io::copy_bidirectional(&mut stream, &mut near);
        let _ = tokio::join!(serve, copy);
    }

    fn seen(&self, site: &str, ip: IpAddr) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64);
        self.devices
            .lock()
            .unwrap()
            .entry(site.to_string())
            .or_default()
            .insert(ip, now);
    }

    async fn handle(
        &self,
        mut req: Request<Incoming>,
        peer: SocketAddr,
        share: &Share,
    ) -> Response<Body> {
        let asked = req
            .headers()
            .get(header::HOST)
            .and_then(|h| h.to_str().ok())
            .or_else(|| req.uri().authority().map(|a| a.as_str()))
            .unwrap_or("")
            .to_ascii_lowercase();
        let address = host::strip_port(&asked).to_string();
        // A web page elsewhere can point a domain of its own at this
        // computer (DNS rebinding); the address itself, it can't fake.
        if !names_this_computer(&address) {
            return html(StatusCode::MISDIRECTED_REQUEST, "unknown host".into());
        }
        let Some(route) = self.routes.get(&share.site) else {
            return html(StatusCode::NOT_FOUND, "this site was removed".into());
        };
        let (port, label, inner) = match share.part {
            Part::Site => (route.port, None, format!("{}.{TLD}", route.name)),
            Part::Helper => (
                route.helper.and(share.bridge),
                Some("the asset server"),
                format!("localhost:{}", route.helper.unwrap_or_default()),
            ),
        };
        let Some(port) = port else {
            return html(StatusCode::BAD_GATEWAY, crate::pages::no_port(&route));
        };

        let rules = self.rules(&address);
        let headers = req.headers_mut();
        self.localize(headers, &address);
        if let Ok(value) = HeaderValue::from_str(&inner) {
            headers.insert(header::HOST, value);
        }
        // Text is translated on its way out: it has to come uncompressed.
        headers.insert(
            header::ACCEPT_ENCODING,
            HeaderValue::from_static("identity"),
        );
        let listen = Listen {
            port: share.port,
            // An HTTPS-only site must believe it is on HTTPS, or it
            // redirects there forever.
            https: route.secure && share.part == Part::Site,
            tunnel: false,
        };
        let head = req.method() == hyper::Method::HEAD;
        let vite_client = req.uri().path().ends_with("/@vite/client");
        let response = self
            .proxy
            .forward(req, &route, port, label, &inner, peer, listen)
            .await;
        let response = match vite_client {
            true => reload_from(response, &route.name, &address).await,
            false => response,
        };
        translate(response, rules, head)
    }

    /// Every address a shared site is known by here, and its address on the
    /// network as this device sees the computer.
    fn rules(&self, address: &str) -> Vec<Rule> {
        let mut rules = Vec::new();
        let mut shares = self.shares.read().unwrap().clone();
        // `shop.test:5173` is the asset server's before it is the site's.
        shares.sort_by_key(|s| s.part == Part::Site);
        for share in shares {
            let Some(route) = self.routes.get(&share.site) else {
                continue;
            };
            let to = format!("{address}:{}", share.port);
            let direct = match share.part {
                Part::Site => {
                    for tld in [TLD, "localhost"] {
                        rules.push(Rule {
                            from: format!("{}.{tld}", route.name),
                            port: None,
                            to: to.clone(),
                        });
                    }
                    route.port
                }
                Part::Helper => route.helper,
            };
            let named = format!("{}.{TLD}", route.name);
            for host in ["localhost", "127.0.0.1", "[::1]", "0.0.0.0", &named] {
                if direct.is_some() {
                    rules.push(Rule {
                        from: host.into(),
                        port: direct,
                        to: to.clone(),
                    });
                }
            }
        }
        rules
    }

    /// `Origin` and `Referer` of a page on the network become the site's own
    /// address, which is what CORS, CSRF and hot reload checks know.
    fn localize(&self, headers: &mut HeaderMap, address: &str) {
        for name in [header::ORIGIN, header::REFERER] {
            let Some(value) = headers.get(&name).and_then(|v| v.to_str().ok()) else {
                continue;
            };
            let Some(rest) = value.strip_prefix("http://") else {
                continue;
            };
            let (authority, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
            let shares = self.shares.read().unwrap();
            let Some(origin) = shares
                .iter()
                .find(|s| authority.eq_ignore_ascii_case(&format!("{address}:{}", s.port)))
                .and_then(|s| Some(local_origin(&self.routes.get(&s.site)?, s.part)))
            else {
                continue;
            };
            if let Ok(value) = HeaderValue::from_str(&format!("{origin}{path}")) {
                headers.insert(name, value);
            }
        }
    }
}

/// Laravel's asset server speaks HTTPS when the site does, and plain HTTP
/// otherwise. This stands before it on loopback and speaks either.
struct Bridge {
    routes: Arc<Routes>,
    site: String,
    connector: TlsConnector,
}

impl Bridge {
    fn new(routes: Arc<Routes>, site: String) -> Arc<Self> {
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let config = rustls::ClientConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .expect("the default provider has the default versions")
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(OwnServer(provider)))
            .with_no_client_auth();
        Arc::new(Self {
            routes,
            site,
            connector: TlsConnector::from(Arc::new(config)),
        })
    }

    async fn serve(self: Arc<Self>, listener: TcpListener) {
        let mut connections = JoinSet::new();
        loop {
            tokio::select! {
                Ok((stream, _)) = listener.accept() => {
                    connections.spawn(self.clone().connection(stream));
                }
                Some(_) = connections.join_next() => {}
            }
        }
    }

    async fn connection(self: Arc<Self>, mut near: TcpStream) {
        let port = self.routes.get(&self.site).and_then(|r| r.helper);
        let Some(port) = port else { return };
        // Tried on every connection: restarted, the server may speak the
        // other one, and plain HTTP refuses a handshake at once.
        for tls in [true, false] {
            let Ok(mut far) = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).await else {
                return;
            };
            if !tls {
                let _ = tokio::io::copy_bidirectional(&mut near, &mut far).await;
                return;
            }
            let Ok(name) = ServerName::try_from(format!("{}.{TLD}", self.site)) else {
                return;
            };
            let handshake = self.connector.connect(name, far);
            if let Ok(Ok(mut far)) =
                tokio::time::timeout(std::time::Duration::from_secs(3), handshake).await
            {
                let _ = tokio::io::copy_bidirectional(&mut near, &mut far).await;
                return;
            }
        }
    }
}

/// The asset server is a process of LocDev's on loopback; its certificate
/// may be LocDev's, the project's own or a throwaway one.
#[derive(Debug)]
struct OwnServer(Arc<rustls::crypto::CryptoProvider>);

impl ServerCertVerifier for OwnServer {
    fn verify_server_cert(
        &self,
        _: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let algorithms = &self.0.signature_verification_algorithms;
        rustls::crypto::verify_tls12_signature(message, cert, dss, algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let algorithms = &self.0.signature_verification_algorithms;
        rustls::crypto::verify_tls13_signature(message, cert, dss, algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}

/// Vite's client connects back to the host its config names, a bare
/// `"shop.test"` in the script: on the network, this computer's address. The
/// protocol, host and port of `server.hmr` are taken out, so the client uses
/// the ones it was loaded from.
async fn reload_from(response: Response<Body>, site: &str, address: &str) -> Response<Body> {
    if response.status() != StatusCode::OK {
        return response;
    }
    let (mut parts, body) = response.into_parts();
    let Ok(body) = body.collect().await else {
        return html(StatusCode::BAD_GATEWAY, "the asset server stopped".into());
    };
    let text = String::from_utf8_lossy(&body.to_bytes())
        .replace(&format!("\"{site}.{TLD}\""), &format!("\"{address}\""));
    let text = [
        ("const socketProtocol = ", " || (importMetaUrl.protocol"),
        ("const socketHost = `${", " || importMetaUrl.hostname"),
        ("const hmrPort = ", ";"),
    ]
    .into_iter()
    .fold(text, |text, (before, after)| {
        without_value(text, before, after)
    });
    parts.headers.remove(header::CONTENT_LENGTH);
    let body = Full::new(Bytes::from(text)).map_err(|never| match never {});
    Response::from_parts(parts, body.boxed())
}

/// The script with `null` for what is between `before` and `after`.
fn without_value(mut script: String, before: &str, after: &str) -> String {
    let start = script.find(before).map(|at| at + before.len());
    if let Some(start) = start
        && let Some(len) = script[start..].find(after)
        && !script[start..start + len].contains('\n')
    {
        script.replace_range(start..start + len, "null");
    }
    script
}

/// Takes the share off the table when its listener ends.
struct Leave(Arc<Lan>, Share);

impl Drop for Leave {
    fn drop(&mut self) {
        self.0.shares.write().unwrap().retain(|s| *s != self.1);
        if self.1.part == Part::Site {
            self.0.devices.lock().unwrap().remove(&self.1.site);
        }
    }
}

fn local_origin(route: &Route, part: Part) -> String {
    match part {
        Part::Site if route.secure => format!("https://{}.{TLD}", route.name),
        Part::Site => format!("http://{}.{TLD}", route.name),
        Part::Helper => format!("http://localhost:{}", route.helper.unwrap_or_default()),
    }
}

/// Only devices on a home or office network: never an address of the
/// internet, should this computer have one.
fn on_the_network(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(ip) => ip.is_private() || ip.is_link_local() || ip.is_loopback(),
        IpAddr::V6(ip) => ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local(),
    }
}

fn names_this_computer(host: &str) -> bool {
    host.trim_start_matches('[')
        .trim_end_matches(']')
        .parse::<IpAddr>()
        .is_ok()
        || host == "localhost"
        || (host.ends_with(".local") && !host.contains('/'))
        || (!host.is_empty() && !host.contains('.'))
}

/// A URL host here, and where it is on the network.
#[derive(Debug, Clone)]
struct Rule {
    from: String,
    /// `None`: whatever port it was written with.
    port: Option<u16>,
    to: String,
}

/// The longest URL start there can be to translate: scheme, escaped
/// slashes, host, port and the character after.
fn longest(rules: &[Rule]) -> usize {
    rules.iter().map(|r| r.from.len()).max().unwrap_or(0) + "https:\\/\\/:65535".len() + 2
}

/// Translates the URLs in `buf` and leaves in it what may be the start of
/// one (nothing when `last`). Only hosts after `//` (or JSON's `\/\/`)
/// count: a name in the text of a page stays.
fn rewrite(buf: &mut Vec<u8>, rules: &[Rule], last: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(buf.len() + 64);
    let mut i = 0;
    let mut after_match = 0;
    while i < buf.len() {
        let rest = &buf[i..];
        let slashes = if rest.starts_with(b"//") {
            2
        } else if rest.starts_with(b"\\/\\/") {
            4
        } else {
            out.push(buf[i]);
            i += 1;
            continue;
        };
        match authority(&rest[slashes..], rules, last) {
            Some((len, to)) => {
                // The network side is plain HTTP.
                if out.ends_with(b"https:") || out.ends_with(b"wss:") {
                    out.truncate(out.len() - 2);
                    out.push(b':');
                }
                out.extend_from_slice(&rest[..slashes]);
                out.extend_from_slice(to.as_bytes());
                i += slashes + len;
                after_match = i;
            }
            None => {
                out.push(buf[i]);
                i += 1;
            }
        }
    }
    let held = if last {
        0
    } else {
        buf[after_match..]
            .iter()
            .rev()
            .take(longest(rules))
            .take_while(|b| b.is_ascii_alphanumeric() || b":/\\.-[]".contains(b))
            .count()
    };
    out.truncate(out.len() - held);
    buf.drain(..buf.len() - held);
    out
}

/// The host (and port) at the start of `text`, when a rule knows it: its
/// length and its translation.
fn authority<'a>(text: &[u8], rules: &'a [Rule], last: bool) -> Option<(usize, &'a str)> {
    for rule in rules {
        let from = rule.from.as_bytes();
        if !text
            .get(..from.len())
            .is_some_and(|t| t.eq_ignore_ascii_case(from))
        {
            continue;
        }
        let mut len = from.len();
        let digits = match text.get(len) {
            Some(b':') => text[len + 1..]
                .iter()
                .take_while(|b| b.is_ascii_digit())
                .count(),
            _ => 0,
        };
        let mut port = None;
        if digits > 0 {
            port = std::str::from_utf8(&text[len + 1..len + 1 + digits])
                .ok()
                .and_then(|p| p.parse::<u16>().ok());
            len += 1 + digits;
        }
        if rule.port.is_some() && rule.port != port {
            continue;
        }
        let more = |b: &u8| b.is_ascii_alphanumeric() || *b == b'-' || *b == b'@';
        match text.get(len) {
            // Whether the name goes on is in the next piece.
            None if !last => continue,
            Some(b'.') if text.get(len + 1).is_none() && !last => continue,
            Some(b'.') if text.get(len + 1).is_some_and(more) => continue,
            Some(b':') if text.get(len + 1).is_none() && !last => continue,
            Some(b) if more(b) => continue,
            _ => return Some((len, &rule.to)),
        }
    }
    None
}

fn translate(response: Response<Body>, rules: Vec<Rule>, head: bool) -> Response<Body> {
    let (mut parts, body) = response.into_parts();
    let headers = &mut parts.headers;
    for name in [
        header::LOCATION,
        header::CONTENT_LOCATION,
        header::REFRESH,
        header::LINK,
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        header::CONTENT_SECURITY_POLICY,
        header::CONTENT_SECURITY_POLICY_REPORT_ONLY,
    ] {
        let values: Vec<HeaderValue> = headers.get_all(&name).iter().cloned().collect();
        headers.remove(&name);
        for value in values {
            let text = rewrite(&mut value.as_bytes().to_vec(), &rules, true);
            headers.append(&name, HeaderValue::from_bytes(&text).unwrap_or(value));
        }
    }
    let cookies: Vec<HeaderValue> = headers
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|v| {
            v.to_str()
                .ok()
                .and_then(cookie)
                .unwrap_or_else(|| v.clone())
        })
        .collect();
    headers.remove(header::SET_COOKIE);
    for value in cookies {
        headers.append(header::SET_COOKIE, value);
    }
    headers.remove(header::STRICT_TRANSPORT_SECURITY);

    let text = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(is_text);
    let whole = parts.status != StatusCode::PARTIAL_CONTENT
        && parts.status != StatusCode::SWITCHING_PROTOCOLS
        && !headers.contains_key(header::CONTENT_ENCODING);
    if !text || !whole {
        return Response::from_parts(parts, body);
    }
    headers.remove(header::CONTENT_LENGTH);
    headers.remove(header::ACCEPT_RANGES);
    if head {
        return Response::from_parts(parts, body);
    }
    let body = Translated {
        inner: body,
        rules,
        held: Vec::new(),
    };
    Response::from_parts(parts, body.boxed())
}

fn is_text(content_type: &str) -> bool {
    let mime = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    // Server-Sent Events come under text/ too: nothing is held at a line end.
    mime.starts_with("text/")
        || mime.ends_with("javascript")
        || mime.ends_with("json")
        || mime.ends_with("xml")
}

/// A cookie for `.shop.test`, or only for HTTPS, would never be stored.
fn cookie(value: &str) -> Option<HeaderValue> {
    let mut parts = value.split(';');
    let mut out = parts.next()?.to_string();
    for part in parts {
        let part = part.trim();
        let name = part.split('=').next().unwrap_or("").trim();
        if name.eq_ignore_ascii_case("domain")
            || name.eq_ignore_ascii_case("secure")
            || name.eq_ignore_ascii_case("partitioned")
        {
            continue;
        }
        out.push_str("; ");
        // `None` is refused without Secure.
        out.push_str(if part.eq_ignore_ascii_case("samesite=none") {
            "SameSite=Lax"
        } else {
            part
        });
    }
    HeaderValue::from_str(&out).ok()
}

/// A text body, translated piece by piece as it arrives.
struct Translated {
    inner: Body,
    rules: Vec<Rule>,
    held: Vec<u8>,
}

impl hyper::body::Body for Translated {
    type Data = Bytes;
    type Error = hyper::Error;

    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, hyper::Error>>> {
        let this = self.get_mut();
        loop {
            match Pin::new(&mut this.inner).poll_frame(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(Some(Err(error))) => return Poll::Ready(Some(Err(error))),
                Poll::Ready(Some(Ok(frame))) => {
                    // Trailers describe the original bytes: dropped.
                    let Ok(data) = frame.into_data() else {
                        continue;
                    };
                    this.held.extend_from_slice(&data);
                    let out = rewrite(&mut this.held, &this.rules, false);
                    if !out.is_empty() {
                        return Poll::Ready(Some(Ok(Frame::data(out.into()))));
                    }
                }
                Poll::Ready(None) => {
                    if this.held.is_empty() {
                        return Poll::Ready(None);
                    }
                    let out = rewrite(&mut this.held, &this.rules, true);
                    return Poll::Ready(Some(Ok(Frame::data(out.into()))));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> Vec<Rule> {
        let rule = |from: &str, port, to: &str| Rule {
            from: from.into(),
            port,
            to: to.into(),
        };
        vec![
            rule("shop.test", None, "192.168.0.7:8800"),
            rule("localhost", Some(5173), "192.168.0.7:8801"),
            rule("[::1]", Some(5173), "192.168.0.7:8801"),
        ]
    }

    #[tokio::test]
    async fn vites_reload_follows_the_page() {
        let client = |protocol: &str, host: &str, port: &str| {
            format!(
                "const socketProtocol = {protocol} || (importMetaUrl.protocol === \"https:\" ? \"wss\" : \"ws\");\n\
                 const hmrPort = {port};\n\
                 const socketHost = `${{{host} || importMetaUrl.hostname}}:${{hmrPort || importMetaUrl.port}}${{\"/\"}}`;\n"
            )
        };
        let inferred = client("null", "null", "null");
        for script in [
            client("\"wss\"", "\"localhost\"", "5173"),
            client("\"wss\"", "\"shop.test\"", "443"),
            inferred.clone(),
        ] {
            let body = Full::new(Bytes::from(script)).map_err(|never| match never {});
            let response = reload_from(Response::new(body.boxed()), "shop", "192.168.0.7").await;
            let body = response.into_body().collect().await.unwrap().to_bytes();
            assert_eq!(String::from_utf8_lossy(&body), inferred);
        }
    }

    #[test]
    fn translates_urls_whole_or_in_pieces() {
        let page = r#"<a href="https://shop.test/cart">shop.test</a> <script src="http://localhost:5173/@vite/client"></script>
<img src="//shop.test:8443/a.png"> {"url":"https:\/\/shop.test\/x","ws":"wss://shop.test"} http://[::1]:5173/a.js
http://api.shop.test/ http://shop.test.br/ http://shop.tester/ http://localhost:3000/ http://localhost/ (see https://shop.test.) http://SHOP.test"#;
        let expected = r#"<a href="http://192.168.0.7:8800/cart">shop.test</a> <script src="http://192.168.0.7:8801/@vite/client"></script>
<img src="//192.168.0.7:8800/a.png"> {"url":"http:\/\/192.168.0.7:8800\/x","ws":"ws://192.168.0.7:8800"} http://192.168.0.7:8801/a.js
http://api.shop.test/ http://shop.test.br/ http://shop.tester/ http://localhost:3000/ http://localhost/ (see http://192.168.0.7:8800.) http://192.168.0.7:8800"#;
        for size in [1, 2, 3, 7, 16, 41, page.len()] {
            let (mut held, mut out) = (Vec::new(), Vec::new());
            for piece in page.as_bytes().chunks(size) {
                held.extend_from_slice(piece);
                out.extend(rewrite(&mut held, &rules(), false));
            }
            out.extend(rewrite(&mut held, &rules(), true));
            assert_eq!(
                String::from_utf8(out).unwrap(),
                expected,
                "pieces of {size}"
            );
        }
    }

    #[test]
    fn a_finished_piece_is_not_held_back() {
        let mut buf = b"<p>first part</p>".to_vec();
        assert_eq!(rewrite(&mut buf, &rules(), false), b"<p>first part</p>");
        assert!(buf.is_empty());
        let mut event = b"data: {\"a\":1}\n\n".to_vec();
        rewrite(&mut event, &rules(), false);
        assert!(event.is_empty());
    }

    #[test]
    fn cookies_fit_a_plain_address() {
        let of = |v: &str| cookie(v).unwrap().to_str().unwrap().to_string();
        assert_eq!(
            of("s=a=b; Path=/; Domain=.shop.test; Secure; HttpOnly; SameSite=None"),
            "s=a=b; Path=/; HttpOnly; SameSite=Lax"
        );
        assert_eq!(of("s=1; SameSite=Strict"), "s=1; SameSite=Strict");
    }

    #[test]
    fn only_the_network_and_this_computers_names() {
        for (ip, ok) in [
            ("192.168.0.20", true),
            ("10.1.2.3", true),
            ("::ffff:172.16.0.9", true),
            ("fe80::1", true),
            ("8.8.8.8", false),
            ("2001:4860::8888", false),
        ] {
            assert_eq!(on_the_network(ip.parse().unwrap()), ok, "{ip}");
        }
        for (host, ok) in [
            ("192.168.0.7", true),
            ("[fe80::1]", true),
            ("my-pc.local", true),
            ("my-pc", true),
            ("evil.example", false),
            ("", false),
        ] {
            assert_eq!(names_this_computer(host), ok, "{host}");
        }
    }
}
