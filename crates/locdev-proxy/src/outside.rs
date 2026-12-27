//! Programs LocDev doesn't run (`locdev forward`, `8001.test`): a container,
//! a dev server in a terminal. LocDev can't tell them about their `.test`
//! address the way it does when it starts a site, so the proxy covers for
//! what they get wrong.

use std::collections::HashSet;
use std::convert::Infallible;
use std::future::{Ready, ready};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::pin::Pin;
use std::sync::Mutex;
use std::task::{Context, Poll};
use std::time::Duration;

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::body::{Frame, Incoming};
use hyper::header::{self, HeaderMap, HeaderValue};
use hyper::{Request, Response, StatusCode};
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::client::legacy::connect::dns::Name;

use crate::{Body, Proxy, host};

/// The name [`Loopback`] resolves; site routes use the IPv4 address itself.
pub(crate) const LOOPBACK: &str = "localhost";

/// Both loopback addresses, without asking the system: `node` listens on
/// `[::1]` alone when told `localhost`, containers often on IPv4 alone.
#[derive(Clone)]
pub(crate) struct Loopback;

impl tower_service::Service<Name> for Loopback {
    type Response = std::array::IntoIter<SocketAddr, 2>;
    type Error = Infallible;
    type Future = Ready<Result<Self::Response, Infallible>>;

    fn poll_ready(&mut self, _: &mut Context<'_>) -> Poll<Result<(), Infallible>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, _: Name) -> Self::Future {
        // The connector puts the URL's port in.
        let addresses: [SocketAddr; 2] = [
            (Ipv4Addr::LOCALHOST, 0).into(),
            (Ipv6Addr::LOCALHOST, 0).into(),
        ];
        ready(Ok(addresses.into_iter()))
    }
}

pub(crate) fn connector() -> HttpConnector<Loopback> {
    let mut connector = HttpConnector::new_with_resolver(Loopback);
    // Loopback answers at once, or refuses (slowly, on Windows).
    connector.set_happy_eyeballs_timeout(Some(Duration::from_millis(30)));
    connector
}

/// Ports whose server refused a `.test` name and took a `.localhost` one.
#[derive(Default)]
pub(crate) struct LocalhostOnly(Mutex<HashSet<u16>>);

impl LocalhostOnly {
    pub fn contains(&self, port: u16) -> bool {
        self.0.lock().unwrap().contains(&port)
    }

    pub fn forget(&self, port: u16) {
        self.0.lock().unwrap().remove(&port);
    }
}

/// How dev servers refuse a host they weren't told about: Vite (and what is
/// built on it), webpack's dev server, the Nuxt CLI. All three always allow
/// `*.localhost`.
const REFUSALS: [&[u8]; 3] = [
    b"Blocked request. This host (",
    b"Invalid Host header",
    crate::NUXT_FORBIDDEN,
];

/// The request as the server's `.localhost` name would have sent it. An
/// `Origin` of the same host follows, so the app still sees a same-origin
/// request; any other `Origin` is left for the app to judge.
pub(crate) fn relabel(headers: &mut HeaderMap, host: &str, twin: &str) {
    let same = headers
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok()?.split_once("://"))
        .filter(|(_, authority)| authority.eq_ignore_ascii_case(host))
        .map(|(scheme, _)| format!("{scheme}://{twin}"));
    if let Some(origin) = same.and_then(|o| HeaderValue::from_str(&o).ok()) {
        headers.insert(header::ORIGIN, origin);
    }
    if let Ok(value) = HeaderValue::from_str(twin) {
        headers.insert(header::HOST, value);
    }
}

/// A redirect to where the program believes it is (`http://localhost:8001`,
/// WordPress in a container) stays on the address the browser used.
pub(crate) fn keep_redirect(headers: &mut HeaderMap, host: &str, port: u16, https: bool) {
    let Some(location) = headers.get(header::LOCATION).and_then(|v| v.to_str().ok()) else {
        return;
    };
    let Some((scheme, rest)) = location.split_once("://") else {
        return;
    };
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return;
    }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, path) = rest.split_at(end);
    let itself = ["localhost", "127.0.0.1", "[::1]"]
        .iter()
        .any(|name| authority.eq_ignore_ascii_case(&format!("{name}:{port}")));
    let twin = crate::localhost_twin(host)
        .is_some_and(|t| host::strip_port(&t).eq_ignore_ascii_case(host::strip_port(authority)));
    if !itself && !twin {
        return;
    }
    let scheme = if https { "https" } else { "http" };
    if let Ok(value) = HeaderValue::from_str(&format!("{scheme}://{host}{path}")) {
        headers.insert(header::LOCATION, value);
    }
}

impl Proxy {
    /// A dev server that refused the page's `.test` host gets it again as
    /// `.localhost`, and everything after it too.
    pub(crate) async fn past_outside_host_check(
        &self,
        response: Response<Incoming>,
        retry: Option<Request<Full<Bytes>>>,
        port: u16,
    ) -> Response<Body> {
        let refused = response.status() == StatusCode::FORBIDDEN
            && response
                .headers()
                .get(header::CONTENT_LENGTH)
                .and_then(|v| v.to_str().ok()?.parse::<usize>().ok())
                .is_none_or(|n| n <= 1024);
        let Some(retry) = retry.filter(|_| refused) else {
            return response.map(|body| body.boxed());
        };
        let (parts, mut body) = response.into_parts();
        // Without a length the body may never end: the first piece is enough.
        let first = body.frame().await;
        let start = match &first {
            Some(Ok(frame)) => frame.data_ref(),
            _ => None,
        };
        if start.is_some_and(|s| REFUSALS.iter().any(|r| s.starts_with(r)))
            && let Ok(again) = self.own.request(retry).await
        {
            self.localhost_only.0.lock().unwrap().insert(port);
            return again.map(|body| body.boxed());
        }
        Response::from_parts(parts, Peeked { first, rest: body }.boxed())
    }
}

/// A body whose first frame was already read.
struct Peeked {
    first: Option<Result<Frame<Bytes>, hyper::Error>>,
    rest: Incoming,
}

impl hyper::body::Body for Peeked {
    type Data = Bytes;
    type Error = hyper::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, hyper::Error>>> {
        match self.first.take() {
            Some(first) => Poll::Ready(Some(first)),
            None => Pin::new(&mut self.rest).poll_frame(cx),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn location(from: &str, https: bool) -> String {
        let mut headers = HeaderMap::new();
        headers.insert(header::LOCATION, HeaderValue::from_str(from).unwrap());
        keep_redirect(&mut headers, "shop.test:7443", 8001, https);
        headers[header::LOCATION].to_str().unwrap().to_string()
    }

    #[test]
    fn redirects_to_the_program_itself_keep_the_address() {
        for own in [
            "http://localhost:8001/wp-admin/?a=1",
            "http://127.0.0.1:8001/wp-admin/?a=1",
            "http://[::1]:8001/wp-admin/?a=1",
            "http://shop.localhost/wp-admin/?a=1",
        ] {
            assert_eq!(
                location(own, true),
                "https://shop.test:7443/wp-admin/?a=1",
                "{own}"
            );
        }
        assert_eq!(
            location("http://localhost:8001", false),
            "http://shop.test:7443"
        );
        for kept in [
            "/login",
            "http://localhost:8002/",
            "https://example.com/",
            "http://localhost:8001.evil.com/",
        ] {
            assert_eq!(location(kept, true), kept);
        }
    }

    #[test]
    fn only_the_same_origin_is_relabelled() {
        let relabelled = |origin: &str| {
            let mut headers = HeaderMap::new();
            headers.insert(header::ORIGIN, HeaderValue::from_str(origin).unwrap());
            relabel(&mut headers, "shop.test", "shop.localhost");
            assert_eq!(headers[header::HOST], "shop.localhost");
            headers[header::ORIGIN].to_str().unwrap().to_string()
        };
        assert_eq!(relabelled("https://shop.test"), "https://shop.localhost");
        assert_eq!(relabelled("https://evil.test"), "https://evil.test");
    }
}
