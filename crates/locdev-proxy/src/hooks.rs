//! Webhooks on their way to a site. The proxy hands each one to an
//! [`Inspector`] before the site sees it, so it's kept even when the site is
//! down, and tells it the answer. What isn't a webhook passes untouched.

use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, ready};
use std::time::{Duration, Instant};

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
pub use hyper::Method;
use hyper::body::{Body as HttpBody, Frame, Incoming, SizeHint};
pub use hyper::header::HeaderMap;
use hyper::header::{self, HeaderName, HeaderValue};
use hyper::{Request, Response, Version};
use hyper_util::client::legacy::Client;
use hyper_util::rt::TokioExecutor;

use crate::{Body, outside};

/// Bigger bodies pass without being kept; services send far less than this
/// (GitHub's limit, one of the largest, is 25 MB, but its usual ones are KBs).
pub const MAX_BODY: usize = 1024 * 1024;
/// How much of the site's answer is kept.
pub const MAX_ANSWER: usize = 64 * 1024;

/// A webhook that came in.
pub struct Received<'a> {
    pub site: &'a str,
    /// By the site's public address.
    pub tunnel: bool,
    pub method: &'a Method,
    /// Path and query.
    pub path: &'a str,
    pub headers: &'a HeaderMap,
    pub body: &'a Bytes,
}

/// What the site did with it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Answer {
    /// `None`: it didn't answer.
    pub status: Option<u16>,
    pub ms: u64,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub truncated: bool,
    pub error: Option<String>,
}

pub trait Inspector: std::fmt::Debug + Send + Sync {
    /// Whether a request with these headers is a webhook. `paths`: the ones
    /// the user listed for the site.
    fn wants(&self, method: &Method, path: &str, headers: &HeaderMap, paths: &[String]) -> bool;
    /// Keeps it; the id goes back to `answered`.
    fn received(&self, hook: Received<'_>) -> Option<String>;
    fn answered(&self, site: &str, id: &str, answer: Answer);
}

/// One webhook waiting for its answer.
pub(crate) struct Pending {
    inspector: Arc<dyn Inspector>,
    site: String,
    id: String,
    started: Instant,
}

impl Pending {
    pub fn new(inspector: Arc<dyn Inspector>, hook: Received<'_>) -> Option<Self> {
        let site = hook.site.to_string();
        let id = inspector.received(hook)?;
        Some(Self {
            inspector,
            site,
            id,
            started: Instant::now(),
        })
    }

    fn ms(&self) -> u64 {
        self.started.elapsed().as_millis() as u64
    }

    pub fn failed(self, error: String) {
        let answer = Answer {
            ms: self.ms(),
            error: Some(error),
            ..Default::default()
        };
        self.inspector.answered(&self.site, &self.id, answer);
    }

    /// The same answer, noted as it goes by.
    pub fn watch(self, response: Response<Body>) -> Response<Body> {
        let (parts, body) = response.into_parts();
        let answer = Answer {
            status: Some(parts.status.as_u16()),
            ms: self.ms(),
            headers: plain(&parts.headers),
            ..Default::default()
        };
        let watched = Watched {
            inner: body,
            answer,
            pending: Some(self),
        };
        Response::from_parts(parts, watched.boxed())
    }
}

/// Headers as text, in lower case.
pub fn plain(headers: &HeaderMap) -> Vec<(String, String)> {
    let text = |v: &HeaderValue| String::from_utf8_lossy(v.as_bytes()).into_owned();
    headers
        .iter()
        .map(|(k, v)| (k.as_str().to_string(), text(v)))
        .collect()
}

/// A response body that keeps its first bytes for the inspector.
struct Watched {
    inner: Body,
    answer: Answer,
    pending: Option<Pending>,
}

impl Watched {
    fn done(&mut self) {
        if let Some(pending) = self.pending.take() {
            let answer = std::mem::take(&mut self.answer);
            pending
                .inspector
                .answered(&pending.site, &pending.id, answer);
        }
    }
}

impl HttpBody for Watched {
    type Data = Bytes;
    type Error = hyper::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, hyper::Error>>> {
        let frame = ready!(Pin::new(&mut self.inner).poll_frame(cx));
        match &frame {
            Some(Ok(frame)) => {
                if let Some(data) = frame.data_ref() {
                    let room = MAX_ANSWER - self.answer.body.len();
                    let kept = &data[..data.len().min(room)];
                    self.answer.body.extend_from_slice(kept);
                    self.answer.truncated |= data.len() > room;
                }
            }
            Some(Err(_)) | None => self.done(),
        }
        Poll::Ready(frame)
    }

    fn is_end_stream(&self) -> bool {
        self.inner.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.inner.size_hint()
    }
}

/// An answer with a known length ends without one last poll, and the sender
/// may hang up halfway: either way, what was seen is noted.
impl Drop for Watched {
    fn drop(&mut self) {
        self.done();
    }
}

/// A request's body: as it comes, or read before being sent.
pub(crate) enum Sent {
    Live(Incoming),
    Read(Full<Bytes>),
    /// Too big to keep: what was read, then the rest.
    Rest(Option<Bytes>, Incoming),
}

impl HttpBody for Sent {
    type Data = Bytes;
    type Error = hyper::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, hyper::Error>>> {
        match &mut *self {
            Self::Rest(first @ Some(_), _) => {
                Poll::Ready(first.take().map(|bytes| Ok(Frame::data(bytes))))
            }
            Self::Live(body) | Self::Rest(None, body) => Pin::new(body).poll_frame(cx),
            Self::Read(body) => Pin::new(body)
                .poll_frame(cx)
                .map(|frame| frame.map(|f| f.map_err(|never| match never {}))),
        }
    }

    fn is_end_stream(&self) -> bool {
        match self {
            Self::Live(body) | Self::Rest(None, body) => body.is_end_stream(),
            Self::Read(body) => body.is_end_stream(),
            Self::Rest(Some(_), _) => false,
        }
    }

    fn size_hint(&self) -> SizeHint {
        match self {
            Self::Live(body) | Self::Rest(None, body) => body.size_hint(),
            Self::Read(body) => body.size_hint(),
            Self::Rest(Some(_), _) => SizeHint::default(),
        }
    }
}

/// Reads a body whole when it isn't bigger than [`MAX_BODY`]; `Err`: the
/// sender hung up.
pub(crate) async fn read(mut body: Incoming) -> Result<(Sent, Option<Bytes>), hyper::Error> {
    if body.size_hint().lower() > MAX_BODY as u64 {
        return Ok((Sent::Live(body), None));
    }
    let mut read = Vec::new();
    while let Some(frame) = body.frame().await {
        let Ok(data) = frame?.into_data() else {
            continue;
        };
        read.extend_from_slice(&data);
        if read.len() > MAX_BODY {
            return Ok((Sent::Rest(Some(read.into()), body), None));
        }
    }
    let bytes = Bytes::from(read);
    Ok((Sent::Read(Full::new(bytes.clone())), Some(bytes)))
}

/// Sends a kept webhook straight to a site's port, as `host`. What belongs to
/// the connection it first came on stays out.
pub async fn deliver(
    port: u16,
    host: &str,
    method: &str,
    path: &str,
    headers: &[(String, String)],
    body: Vec<u8>,
) -> Answer {
    let started = Instant::now();
    let failed = |error: String| Answer {
        ms: started.elapsed().as_millis() as u64,
        error: Some(error),
        ..Default::default()
    };
    let request = Request::builder()
        .method(method)
        .version(Version::HTTP_11)
        .uri(format!("http://{}:{port}{path}", outside::LOOPBACK))
        .body(Full::new(Bytes::from(body)));
    let mut request = match request {
        Ok(request) => request,
        Err(error) => return failed(error.to_string()),
    };
    for (name, value) in headers {
        if let (Ok(name), Ok(value)) = (
            HeaderName::from_bytes(name.as_bytes()),
            HeaderValue::from_bytes(value.as_bytes()),
        ) {
            request.headers_mut().append(name, value);
        }
    }
    crate::strip_hop_by_hop(request.headers_mut(), false);
    request.headers_mut().remove(header::CONTENT_LENGTH);
    if let Ok(host) = HeaderValue::from_str(host) {
        request.headers_mut().insert(header::HOST, host);
    }

    let client: Client<_, Full<Bytes>> =
        Client::builder(TokioExecutor::new()).build(outside::connector());
    let exchange = async {
        let response = client.request(request).await.map_err(|e| {
            if e.is_connect() {
                "the site isn't running".to_string()
            } else {
                format!("the site closed the connection: {e}")
            }
        })?;
        let mut answer = Answer {
            status: Some(response.status().as_u16()),
            headers: plain(response.headers()),
            ..Default::default()
        };
        let mut body = response.into_body();
        while let Some(frame) = body.frame().await {
            let Some(data) = frame.ok().and_then(|f| f.into_data().ok()) else {
                continue;
            };
            let room = MAX_ANSWER - answer.body.len();
            answer.body.extend_from_slice(&data[..data.len().min(room)]);
            if data.len() > room {
                answer.truncated = true;
                break;
            }
        }
        Ok::<_, String>(answer)
    };
    match tokio::time::timeout(Duration::from_secs(30), exchange).await {
        Ok(Ok(answer)) => Answer {
            ms: started.elapsed().as_millis() as u64,
            ..answer
        },
        Ok(Err(error)) => failed(error),
        Err(_) => failed("the site didn't answer in 30 seconds".into()),
    }
}
