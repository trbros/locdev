//! The S3-compatible server a site uses instead of the real service. It
//! checks signatures, dates and expiry the way S3 does, so a link that
//! expired or was signed for another file fails here too.
//!
//! Not S3: any origin may call it (a real bucket needs its CORS rules), and
//! versioning, encryption, policies and lifecycle rules don't exist.

use std::collections::{BTreeMap, VecDeque};
use std::convert::Infallible;
use std::io::{Read, Seek, SeekFrom, Write};
use std::sync::{Arc, Mutex};

use base64::Engine;
use bytes::Bytes;
use http_body_util::combinators::BoxBody;
use http_body_util::{BodyExt, Full, StreamBody};
use hyper::body::{Body, Frame};
use hyper::header::{HeaderMap, HeaderName, HeaderValue};
use hyper::{Method, Request, Response, StatusCode};
use locdev_core::model::now_ms;
use locdev_core::storage::{StorageRequest, check_bucket};
use md5::{Digest, Md5};
use tokio::sync::mpsc;

use crate::sigv4::{self, Canonical, MAX_EXPIRES, UNSIGNED};
use crate::store::{Meta, Object, Store};
use crate::xml::{self, escape};

type Out = Response<BoxBody<Bytes, std::io::Error>>;

/// S3's own limit for a single PUT.
const MAX_FILE: u64 = 5 * 1024 * 1024 * 1024;
/// XML documents and HTML forms are read whole.
const MAX_XML: usize = 4 * 1024 * 1024;
const MAX_FORM: usize = 256 * 1024 * 1024;
const LOG: usize = 200;
const CHUNK: usize = 64 * 1024;

/// Who an access key belongs to.
pub struct Account {
    pub site: String,
    pub secret: String,
}

/// A site's keys on LocDev's server. The secret follows from `root`, so it
/// doesn't change between starts and one site's says nothing of another's.
pub fn local_keys(root: &[u8], site: &str) -> (String, String) {
    let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, root);
    let tag = ring::hmac::sign(&key, site.as_bytes());
    let secret = tag.as_ref()[..20]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    (format!("{LOCAL_KEY}{site}"), secret)
}

/// 32 random bytes for [`local_keys`].
pub fn random_key() -> std::io::Result<Vec<u8>> {
    use ring::rand::SecureRandom;
    let mut key = vec![0; 32];
    ring::rand::SystemRandom::new()
        .fill(&mut key)
        .map_err(|_| std::io::Error::other("no randomness"))?;
    Ok(key)
}

/// What the access keys of LocDev's own server start with.
pub const LOCAL_KEY: &str = "locdev-";

pub trait Accounts: Send + Sync + 'static {
    fn find(&self, access_key: &str) -> Option<Account>;
}

pub struct Server {
    pub store: Store,
    accounts: Box<dyn Accounts>,
    log: Mutex<VecDeque<(Option<String>, StorageRequest)>>,
}

#[derive(Debug)]
struct Refusal {
    status: StatusCode,
    code: &'static str,
    message: String,
}

fn refuse(status: u16, code: &'static str, message: impl Into<String>) -> Refusal {
    Refusal {
        status: StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_REQUEST),
        code,
        message: message.into(),
    }
}

impl From<std::io::Error> for Refusal {
    fn from(e: std::io::Error) -> Self {
        tracing::warn!(error = %e, "storage");
        refuse(500, "InternalError", e.to_string())
    }
}

type Reply = Result<Out, Refusal>;

struct Call {
    method: Method,
    bucket: String,
    key: String,
    query: Vec<(String, String)>,
    headers: HeaderMap,
    /// The site that signed; `None` for an anonymous request.
    site: Option<String>,
    /// `x-amz-content-sha256`, when it is a hash to check.
    payload: Option<String>,
}

impl Call {
    fn param(&self, name: &str) -> Option<&str> {
        param(&self.query, name)
    }

    fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name)?.to_str().ok()
    }
}

fn param<'a>(query: &'a [(String, String)], name: &str) -> Option<&'a str> {
    query
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.as_str())
}

fn full(bytes: impl Into<Bytes>) -> BoxBody<Bytes, std::io::Error> {
    Full::new(bytes.into())
        .map_err(|never: Infallible| match never {})
        .boxed()
}

fn empty(status: u16) -> Out {
    let mut out = Response::new(full(""));
    *out.status_mut() = StatusCode::from_u16(status).unwrap_or(StatusCode::OK);
    out
}

fn document(status: StatusCode, body: String) -> Out {
    let mut out = Response::new(full(format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n{body}"
    )));
    *out.status_mut() = status;
    let kind = HeaderValue::from_static("application/xml");
    out.headers_mut().insert("content-type", kind);
    out
}

fn ok(body: String) -> Reply {
    Ok(document(StatusCode::OK, body))
}

fn set(out: &mut Out, name: &str, value: &str) {
    if let (Ok(name), Ok(value)) = (
        HeaderName::try_from(name),
        HeaderValue::from_bytes(value.as_bytes()),
    ) {
        out.headers_mut().insert(name, value);
    }
}

fn no_key(key: &str) -> Refusal {
    refuse(404, "NoSuchKey", format!("`{key}` does not exist."))
}

impl Server {
    pub fn new(store: Store, accounts: Box<dyn Accounts>) -> Self {
        Self {
            store,
            accounts,
            log: Mutex::default(),
        }
    }

    /// Newest first; `None` is every site.
    pub fn requests(&self, site: Option<&str>) -> Vec<StorageRequest> {
        let log = self.log.lock().unwrap();
        log.iter()
            .rev()
            .filter(|(owner, _)| site.is_none() || owner.as_deref() == site)
            .map(|(_, r)| r.clone())
            .collect()
    }

    pub async fn serve(self: Arc<Self>, listener: tokio::net::TcpListener) {
        loop {
            let Ok((stream, _)) = listener.accept().await else {
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                continue;
            };
            let server = self.clone();
            tokio::spawn(async move {
                let service = hyper::service::service_fn(move |request| {
                    let server = server.clone();
                    async move { Ok::<_, Infallible>(server.answer(request).await) }
                });
                // A client that goes away mid-request is nobody's error.
                let _ = hyper::server::conn::http1::Builder::new()
                    .serve_connection(hyper_util::rt::TokioIo::new(stream), service)
                    .await;
            });
        }
    }

    async fn answer<B>(&self, request: Request<B>) -> Out
    where
        B: Body<Data = Bytes> + Send + Unpin,
        B::Error: std::fmt::Display,
    {
        let (parts, body) = request.into_parts();
        let origin = parts.headers.get("origin").cloned();
        let asked = parts.headers.get("access-control-request-headers").cloned();
        let raw_path = parts.uri.path();
        let path = sigv4::decode(raw_path);
        let query = sigv4::parse_query(parts.uri.query().unwrap_or(""));
        let (bucket, key) = path
            .as_deref()
            .map(|p| p.trim_start_matches('/'))
            .map(|p| p.split_once('/').unwrap_or((p, "")))
            .map(|(b, k)| (b.to_string(), k.to_string()))
            .unwrap_or_default();
        let mut call = Call {
            method: parts.method,
            bucket,
            key,
            query: query.clone().unwrap_or_default(),
            headers: parts.headers,
            site: None,
            payload: None,
        };

        let mut out = if call.method == Method::OPTIONS {
            empty(200)
        } else {
            let reply = match (path, query) {
                (Some(path), Some(_)) => self.handle(&mut call, &path, body).await,
                _ => Err(refuse(400, "InvalidURI", "Couldn't parse the URI.")),
            };
            let error = reply
                .as_ref()
                .err()
                .map(|e| format!("{}: {}", e.code, e.message));
            let out = reply.unwrap_or_else(|e| refusal(&call, e));
            self.record(&call, out.status(), error);
            out
        };
        // A bucket has rules for this; here every site of yours is allowed.
        if let Some(origin) = origin {
            let headers = out.headers_mut();
            headers.insert("access-control-allow-origin", origin);
            headers.insert("vary", HeaderValue::from_static("Origin"));
            headers.insert(
                "access-control-expose-headers",
                HeaderValue::from_static("ETag, Content-Length, Content-Range, x-amz-request-id"),
            );
            if call.method == Method::OPTIONS {
                headers.insert(
                    "access-control-allow-methods",
                    HeaderValue::from_static("GET, HEAD, PUT, POST, DELETE"),
                );
                headers.insert("access-control-max-age", HeaderValue::from_static("600"));
                headers.insert(
                    "access-control-allow-private-network",
                    HeaderValue::from_static("true"),
                );
                if let Some(asked) = asked {
                    headers.insert("access-control-allow-headers", asked);
                }
            }
        }
        out
    }

    fn record(&self, call: &Call, status: StatusCode, error: Option<String>) {
        // LocDev's own reads for the app aren't the site's traffic.
        if call.headers.contains_key("x-locdev-app") {
            return;
        }
        let site = call.site.clone().or_else(|| self.store.owner(&call.bucket));
        let mut log = self.log.lock().unwrap();
        if log.len() == LOG {
            log.pop_front();
        }
        log.push_back((
            site,
            StorageRequest {
                at: now_ms(),
                method: call.method.to_string(),
                bucket: call.bucket.clone(),
                key: call.key.clone(),
                status: status.as_u16(),
                signed_url: call.param("X-Amz-Signature").is_some(),
                error,
            },
        ));
    }

    async fn handle<B>(&self, call: &mut Call, path: &str, body: B) -> Reply
    where
        B: Body<Data = Bytes> + Send + Unpin,
        B::Error: std::fmt::Display,
    {
        if call.method == Method::POST
            && call.key.is_empty()
            && call
                .header("content-type")
                .is_some_and(|t| t.starts_with("multipart/form-data"))
        {
            return self.form(call, body).await;
        }
        self.authenticate(call, path)?;
        if call.bucket.is_empty() {
            return self.list_buckets(call);
        }
        self.authorize(call)?;
        if call.key.is_empty() {
            self.bucket(call, body).await
        } else {
            self.object(call, body).await
        }
    }

    // Who is asking.

    fn authenticate(&self, call: &mut Call, path: &str) -> Result<(), Refusal> {
        let now = now_ms() / 1000;
        let malformed = || {
            refuse(
                400,
                "AuthorizationQueryParametersError",
                "The signature parameters are incomplete.",
            )
        };
        let (credential, date, signed, signature, query, payload) = if let Some(signature) =
            call.param("X-Amz-Signature")
        {
            let need = |name: &str| call.param(name).ok_or_else(malformed);
            if need("X-Amz-Algorithm")? != "AWS4-HMAC-SHA256" {
                return Err(malformed());
            }
            let date = need("X-Amz-Date")?.to_string();
            let expires: u64 = need("X-Amz-Expires")?.parse().map_err(|_| malformed())?;
            if !(1..=MAX_EXPIRES).contains(&expires) {
                return Err(refuse(
                    400,
                    "AuthorizationQueryParametersError",
                    "X-Amz-Expires must be between 1 second and a week (604800 seconds).",
                ));
            }
            let start = sigv4::parse_date(&date).ok_or_else(malformed)?;
            if now > start + expires {
                return Err(refuse(
                    403,
                    "AccessDenied",
                    format!(
                        "Request has expired: the link was good for {expires} seconds, {} seconds ago.",
                        now - start - expires
                    ),
                ));
            }
            if start > now + 900 {
                return Err(refuse(403, "AccessDenied", "Request is not yet valid"));
            }
            let query: Vec<_> = call
                .query
                .iter()
                .filter(|(k, _)| k != "X-Amz-Signature")
                .cloned()
                .collect();
            let payload = call
                .param("X-Amz-Content-Sha256")
                .or(call.header("x-amz-content-sha256"))
                .unwrap_or(UNSIGNED);
            (
                need("X-Amz-Credential")?.to_string(),
                date,
                need("X-Amz-SignedHeaders")?.to_string(),
                signature.to_string(),
                query,
                payload.to_string(),
            )
        } else if let Some(value) = call.header("authorization") {
            let bad = || {
                refuse(
                    400,
                    "AuthorizationHeaderMalformed",
                    "The authorization header isn't Signature Version 4.",
                )
            };
            let fields: BTreeMap<&str, &str> = value
                .strip_prefix("AWS4-HMAC-SHA256")
                .ok_or_else(bad)?
                .split(',')
                .filter_map(|f| f.trim().split_once('='))
                .collect();
            let field = |name: &str| fields.get(name).map(|s| s.to_string()).ok_or_else(bad);
            let date = call.header("x-amz-date").ok_or_else(bad)?.to_string();
            let at = sigv4::parse_date(&date).ok_or_else(bad)?;
            if at.abs_diff(now) > 900 {
                return Err(refuse(
                    403,
                    "RequestTimeTooSkewed",
                    "The difference between the request time and the current time is too large.",
                ));
            }
            (
                field("Credential")?,
                date,
                field("SignedHeaders")?,
                field("Signature")?,
                call.query.clone(),
                call.header("x-amz-content-sha256")
                    .unwrap_or(UNSIGNED)
                    .to_string(),
            )
        } else {
            return Ok(());
        };

        let (access_key, scope) = sigv4::parse_credential(&credential).ok_or_else(malformed)?;
        let account = self.account(&access_key)?;
        let headers: Vec<(String, String)> = signed
            .split(';')
            .map(|name| {
                let values: Vec<&str> = call
                    .headers
                    .get_all(name)
                    .iter()
                    .filter_map(|v| v.to_str().ok())
                    .collect();
                (name.to_string(), values.join(","))
            })
            .collect();
        if !headers.iter().any(|(k, _)| k == "host") {
            return Err(malformed());
        }
        let canonical = Canonical {
            method: call.method.as_str(),
            path,
            query: &query,
            headers: &headers,
            payload: &payload,
        };
        let text = canonical.string_to_sign(&date, &scope);
        if !date.starts_with(&scope.date) || !scope.verify(&account.secret, &text, &signature) {
            // What usually differs, so the developer has where to look.
            let missing: Vec<&str> = headers
                .iter()
                .filter(|(_, v)| v.is_empty())
                .map(|(k, _)| k.as_str())
                .collect();
            let hint = if missing.is_empty() {
                format!(
                    "It was signed for these headers: {signed}. The method, the path, the query and those headers have to be the ones signed."
                )
            } else {
                format!(
                    "The signature covers a header that didn't come: {}.",
                    missing.join(", ")
                )
            };
            return Err(refuse(
                403,
                "SignatureDoesNotMatch",
                format!(
                    "The request signature we calculated does not match the signature you provided. {hint}"
                ),
            ));
        }
        call.site = Some(account.site);
        call.payload = (payload.len() == 64).then_some(payload);
        Ok(())
    }

    fn account(&self, access_key: &str) -> Result<Account, Refusal> {
        self.accounts.find(access_key).ok_or_else(|| {
            refuse(
                403,
                "InvalidAccessKeyId",
                "The AWS Access Key Id you provided does not exist in LocDev. Restart the site so it gets the current one.",
            )
        })
    }

    /// Whether that site can touch this bucket.
    fn authorize(&self, call: &Call) -> Result<(), Refusal> {
        let creating = call.method == Method::PUT && call.key.is_empty() && call.query.is_empty();
        let owner = self.store.owner(&call.bucket);
        let denied = || refuse(403, "AccessDenied", "Access Denied");
        match (&call.site, owner) {
            (Some(_), None) if creating => Ok(()),
            (Some(site), Some(owner)) if *site == owner => Ok(()),
            (Some(_), Some(_)) => Err(denied()),
            (_, None) => Err(refuse(
                404,
                "NoSuchBucket",
                "The specified bucket does not exist",
            )),
            (None, Some(_)) => {
                let read = matches!(call.method, Method::GET | Method::HEAD)
                    && !call.key.is_empty()
                    && param(&call.query, "uploadId").is_none();
                let object = self.store.get(&call.bucket, &call.key);
                if read && object.is_some_and(|o| o.public) {
                    Ok(())
                } else {
                    Err(refuse(
                        403,
                        "AccessDenied",
                        "Access Denied: the file is private and the request has no signature.",
                    ))
                }
            }
        }
    }

    // Buckets.

    fn list_buckets(&self, call: &Call) -> Reply {
        let site = call
            .site
            .as_deref()
            .ok_or_else(|| refuse(403, "AccessDenied", "Access Denied"))?;
        let buckets: String = self
            .store
            .buckets_of(site)
            .into_iter()
            .map(|(name, created)| {
                format!(
                    "<Bucket><Name>{name}</Name><CreationDate>{}</CreationDate></Bucket>",
                    sigv4::iso_date(created)
                )
            })
            .collect();
        ok(format!(
            "<ListAllMyBucketsResult xmlns=\"{NS}\"><Owner><ID>locdev</ID></Owner><Buckets>{buckets}</Buckets></ListAllMyBucketsResult>"
        ))
    }

    async fn bucket<B>(&self, call: &Call, body: B) -> Reply
    where
        B: Body<Data = Bytes> + Send + Unpin,
        B::Error: std::fmt::Display,
    {
        match call.method {
            Method::PUT if call.query.is_empty() => {
                check_bucket(&call.bucket).map_err(|e| refuse(400, "InvalidBucketName", e))?;
                let site = call.site.as_deref().unwrap_or_default();
                if !self.store.create(&call.bucket, site)? {
                    return Err(refuse(
                        409,
                        "BucketAlreadyOwnedByYou",
                        "Your previous request to create the named bucket succeeded and you already own it.",
                    ));
                }
                let mut out = empty(200);
                set(&mut out, "location", &format!("/{}", call.bucket));
                Ok(out)
            }
            Method::HEAD => Ok(empty(200)),
            Method::DELETE if call.query.is_empty() => {
                if !self.store.remove_bucket(&call.bucket)? {
                    return Err(refuse(
                        409,
                        "BucketNotEmpty",
                        "The bucket you tried to delete is not empty",
                    ));
                }
                Ok(empty(204))
            }
            Method::GET if call.param("location").is_some() => ok(format!(
                "<LocationConstraint xmlns=\"{NS}\"></LocationConstraint>"
            )),
            Method::GET => self.list(call),
            Method::POST if call.param("delete").is_some() => {
                let raw = collect(body, MAX_XML).await?;
                let text = String::from_utf8_lossy(&raw);
                let quiet = xml::text(&text, "Quiet").as_deref() == Some("true");
                let mut out = String::new();
                for object in xml::blocks(&text, "Object") {
                    let Some(key) = xml::text(object, "Key") else {
                        continue;
                    };
                    self.store.delete(&call.bucket, &key)?;
                    if !quiet {
                        out += &format!("<Deleted><Key>{}</Key></Deleted>", escape(&key));
                    }
                }
                ok(format!("<DeleteResult xmlns=\"{NS}\">{out}</DeleteResult>"))
            }
            _ => Err(unknown()),
        }
    }

    fn list(&self, call: &Call) -> Reply {
        // Settings of a bucket that LocDev doesn't have.
        const SETTINGS: [&str; 10] = [
            "acl",
            "cors",
            "encryption",
            "lifecycle",
            "policy",
            "tagging",
            "uploads",
            "versioning",
            "versions",
            "website",
        ];
        if SETTINGS.iter().any(|s| call.param(s).is_some()) {
            return Err(unknown());
        }
        let v2 = call.param("list-type") == Some("2");
        let prefix = call.param("prefix").unwrap_or("");
        let delimiter = call.param("delimiter");
        let limit = match call.param("max-keys") {
            Some(n) => n
                .parse::<usize>()
                .map_err(|_| refuse(400, "InvalidArgument", "max-keys isn't a number"))?
                .min(1000),
            None => 1000,
        };
        let token = call
            .param("continuation-token")
            .map(|t| {
                base64::engine::general_purpose::URL_SAFE_NO_PAD
                    .decode(t)
                    .ok()
                    .and_then(|b| String::from_utf8(b).ok())
                    .ok_or_else(|| {
                        refuse(
                            400,
                            "InvalidArgument",
                            "The continuation token is incorrect",
                        )
                    })
            })
            .transpose()?;
        let after = token
            .as_deref()
            .or(call.param(if v2 { "start-after" } else { "marker" }));
        let page = self
            .store
            .list(&call.bucket, prefix, delimiter, after, limit);
        // SDKs ask for it, so that any character survives the XML.
        let encoded = call.param("encoding-type") == Some("url");
        let name = |text: &str| {
            if encoded {
                sigv4::encode(text, false)
            } else {
                escape(text)
            }
        };
        let mut out = format!(
            "<Name>{}</Name><Prefix>{}</Prefix><MaxKeys>{limit}</MaxKeys><IsTruncated>{}</IsTruncated>",
            call.bucket,
            name(prefix),
            page.next.is_some() && limit > 0
        );
        if let Some(d) = delimiter {
            out += &format!("<Delimiter>{}</Delimiter>", name(d));
        }
        if encoded {
            out += "<EncodingType>url</EncodingType>";
        }
        if v2 {
            out += &format!(
                "<KeyCount>{}</KeyCount>",
                page.objects.len() + page.prefixes.len()
            );
            if let Some(next) = &page.next {
                let token = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(next);
                out += &format!("<NextContinuationToken>{token}</NextContinuationToken>");
            }
        } else {
            out += &format!("<Marker>{}</Marker>", name(after.unwrap_or("")));
            if let Some(next) = &page.next {
                out += &format!("<NextMarker>{}</NextMarker>", name(next));
            }
        }
        for o in &page.objects {
            out += &format!(
                "<Contents><Key>{}</Key><LastModified>{}</LastModified><ETag>&quot;{}&quot;</ETag><Size>{}</Size><StorageClass>STANDARD</StorageClass></Contents>",
                name(&o.key),
                sigv4::iso_date(o.modified),
                o.etag,
                o.size
            );
        }
        for p in &page.prefixes {
            out += &format!(
                "<CommonPrefixes><Prefix>{}</Prefix></CommonPrefixes>",
                name(p)
            );
        }
        ok(format!(
            "<ListBucketResult xmlns=\"{NS}\">{out}</ListBucketResult>"
        ))
    }

    // Files.

    async fn object<B>(&self, call: &Call, body: B) -> Reply
    where
        B: Body<Data = Bytes> + Send + Unpin,
        B::Error: std::fmt::Display,
    {
        if call.key.len() > 1024 {
            return Err(refuse(400, "KeyTooLongError", "Your key is too long"));
        }
        let bucket = &call.bucket;
        let key = &call.key;
        if call.param("tagging").is_some() || call.param("retention").is_some() {
            return Err(unknown());
        }
        match call.method {
            Method::GET | Method::HEAD if call.param("acl").is_some() => {
                let object = self.store.get(bucket, key).ok_or_else(|| no_key(key))?;
                let mut grants = grant(
                    "<Grantee xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xsi:type=\"CanonicalUser\"><ID>locdev</ID></Grantee>",
                    "FULL_CONTROL",
                );
                if object.public {
                    grants += &grant(
                        "<Grantee xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xsi:type=\"Group\"><URI>http://acs.amazonaws.com/groups/global/AllUsers</URI></Grantee>",
                        "READ",
                    );
                }
                ok(format!(
                    "<AccessControlPolicy xmlns=\"{NS}\"><Owner><ID>locdev</ID></Owner><AccessControlList>{grants}</AccessControlList></AccessControlPolicy>"
                ))
            }
            Method::PUT if call.param("acl").is_some() => {
                self.store.get(bucket, key).ok_or_else(|| no_key(key))?;
                self.store.set_public(bucket, key, public(call))?;
                Ok(empty(200))
            }
            Method::GET if call.param("uploadId").is_some() => {
                let id = call.param("uploadId").unwrap_or_default();
                self.store.upload(bucket, id).ok_or_else(no_upload)?;
                let parts: String = self
                    .store
                    .parts(bucket, id)
                    .into_iter()
                    .map(|(n, etag, size)| format!("<Part><PartNumber>{n}</PartNumber><ETag>&quot;{etag}&quot;</ETag><Size>{size}</Size></Part>"))
                    .collect();
                ok(format!(
                    "<ListPartsResult xmlns=\"{NS}\"><Bucket>{bucket}</Bucket><Key>{}</Key><UploadId>{id}</UploadId><IsTruncated>false</IsTruncated>{parts}</ListPartsResult>",
                    escape(key)
                ))
            }
            Method::GET | Method::HEAD => self.read(call),
            Method::PUT if call.header("x-amz-copy-source").is_some() => self.copy(call),
            Method::PUT => {
                let part = match (call.param("partNumber"), call.param("uploadId")) {
                    (Some(n), Some(id)) => {
                        let number: u32 = n
                            .parse()
                            .ok()
                            .filter(|n| (1..=10_000).contains(n))
                            .ok_or_else(|| {
                                refuse(
                                    400,
                                    "InvalidArgument",
                                    "Part number must be an integer between 1 and 10000, inclusive",
                                )
                            })?;
                        self.store.upload(bucket, id).ok_or_else(no_upload)?;
                        Some((number, id))
                    }
                    _ => None,
                };
                let (file, etag) = self.receive(call, body).await?;
                match part {
                    Some((number, id)) => self.store.put_part(bucket, id, number, file, &etag)?,
                    None => {
                        self.store
                            .put(bucket, key, file, etag.clone(), meta(call))?;
                    }
                }
                let mut out = empty(200);
                set(&mut out, "etag", &format!("\"{etag}\""));
                Ok(out)
            }
            Method::POST if call.param("uploads").is_some() => {
                let id = self.store.start_upload(bucket, key, &meta(call))?;
                ok(format!(
                    "<InitiateMultipartUploadResult xmlns=\"{NS}\"><Bucket>{bucket}</Bucket><Key>{}</Key><UploadId>{id}</UploadId></InitiateMultipartUploadResult>",
                    escape(key)
                ))
            }
            Method::POST if call.param("uploadId").is_some() => self.complete(call, body).await,
            Method::DELETE => {
                match call.param("uploadId") {
                    Some(id) => self.store.abort_upload(bucket, id)?,
                    None => self.store.delete(bucket, key)?,
                }
                Ok(empty(204))
            }
            _ => Err(unknown()),
        }
    }

    fn read(&self, call: &Call) -> Reply {
        let object = self
            .store
            .get(&call.bucket, &call.key)
            .ok_or_else(|| no_key(&call.key))?;
        let etag = format!("\"{}\"", object.etag);
        let same = |list: &str| {
            list.split(',')
                .any(|t| matches!(t.trim(), "*") || t.trim().trim_start_matches("W/") == etag)
        };
        if call.header("if-match").is_some_and(|m| !same(m)) {
            return Err(refuse(412, "PreconditionFailed", "The file changed."));
        }
        let mut out = empty(200);
        describe(&mut out, &object);
        // Only a signed request may change what a file says about itself.
        if call.site.is_some() {
            for (param, header) in [
                ("response-content-type", "content-type"),
                ("response-content-disposition", "content-disposition"),
                ("response-cache-control", "cache-control"),
                ("response-content-encoding", "content-encoding"),
                ("response-content-language", "content-language"),
                ("response-expires", "expires"),
            ] {
                if let Some(value) = call.param(param) {
                    set(&mut out, header, value);
                }
            }
        }
        if call.header("if-none-match").is_some_and(same) {
            *out.status_mut() = StatusCode::NOT_MODIFIED;
            return Ok(out);
        }
        let mut start = 0;
        let mut length = object.size;
        if let Some(range) = call.header("range").and_then(|r| r.strip_prefix("bytes=")) {
            let (from, to) = span(range, object.size).ok_or_else(|| {
                refuse(
                    416,
                    "InvalidRange",
                    "The requested range is not satisfiable",
                )
            })?;
            start = from;
            length = to - from + 1;
            *out.status_mut() = StatusCode::PARTIAL_CONTENT;
            let value = format!("bytes {from}-{to}/{}", object.size);
            set(&mut out, "content-range", &value);
        }
        set(&mut out, "content-length", &length.to_string());
        if call.method == Method::GET {
            let mut file = self.store.data(&call.bucket, &call.key)?;
            file.seek(SeekFrom::Start(start))?;
            *out.body_mut() = stream(file, length);
        }
        Ok(out)
    }

    fn copy(&self, call: &Call) -> Reply {
        let source = call.header("x-amz-copy-source").unwrap_or_default();
        let source = source.split("?versionId=").next().unwrap_or_default();
        let source = sigv4::decode(source).unwrap_or_default();
        let (bucket, key) = source
            .trim_start_matches('/')
            .split_once('/')
            .ok_or_else(|| refuse(400, "InvalidArgument", "x-amz-copy-source isn't bucket/key"))?;
        if self.store.owner(bucket) != call.site {
            return Err(refuse(403, "AccessDenied", "Access Denied"));
        }
        let object = self.store.get(bucket, key).ok_or_else(|| no_key(key))?;
        let mut file = self.store.temp(&call.bucket)?;
        std::io::copy(&mut self.store.data(bucket, key)?, &mut file)?;
        let mut new = meta(call);
        if call.header("x-amz-metadata-directive") != Some("REPLACE") {
            new.content_type = Some(object.content_type);
            new.headers = object.headers;
        }
        if let (Some(part), Some(id)) = (call.param("partNumber"), call.param("uploadId")) {
            if call.header("x-amz-copy-source-range").is_some() {
                return Err(unknown());
            }
            let number = part.parse().map_err(|_| unknown())?;
            self.store
                .put_part(&call.bucket, id, number, file, &object.etag)?;
            return ok(format!(
                "<CopyPartResult xmlns=\"{NS}\"><ETag>&quot;{}&quot;</ETag><LastModified>{}</LastModified></CopyPartResult>",
                object.etag,
                sigv4::iso_date(now_ms())
            ));
        }
        let object = self
            .store
            .put(&call.bucket, &call.key, file, object.etag, new)?;
        ok(format!(
            "<CopyObjectResult xmlns=\"{NS}\"><ETag>&quot;{}&quot;</ETag><LastModified>{}</LastModified></CopyObjectResult>",
            object.etag,
            sigv4::iso_date(object.modified)
        ))
    }

    async fn complete<B>(&self, call: &Call, body: B) -> Reply
    where
        B: Body<Data = Bytes> + Send + Unpin,
        B::Error: std::fmt::Display,
    {
        let id = call.param("uploadId").unwrap_or_default();
        let (key, meta) = self
            .store
            .upload(&call.bucket, id)
            .filter(|(key, _)| *key == call.key)
            .ok_or_else(no_upload)?;
        let raw = collect(body, MAX_XML).await?;
        let text = String::from_utf8_lossy(&raw);
        let have = self.store.parts(&call.bucket, id);
        let mut numbers = Vec::new();
        let mut digests = Md5::new();
        for part in xml::blocks(&text, "Part") {
            let number = xml::text(part, "PartNumber").and_then(|n| n.parse::<u32>().ok());
            let etag = xml::text(part, "ETag").unwrap_or_default();
            let found = have
                .iter()
                .find(|(n, e, _)| Some(*n) == number && e == etag.trim_matches('"'));
            let (number, etag, _) = found.ok_or_else(|| {
                refuse(
                    400,
                    "InvalidPart",
                    "One or more of the specified parts could not be found.",
                )
            })?;
            if numbers.last().is_some_and(|last| last >= number) {
                return Err(refuse(
                    400,
                    "InvalidPartOrder",
                    "The list of parts was not in ascending order.",
                ));
            }
            numbers.push(*number);
            for pair in etag.as_bytes().chunks(2) {
                let byte = std::str::from_utf8(pair)
                    .ok()
                    .and_then(|p| u8::from_str_radix(p, 16).ok());
                digests.update([byte.unwrap_or(0)]);
            }
        }
        if numbers.is_empty() {
            return Err(refuse(400, "MalformedXML", "No parts."));
        }
        let file = self.store.join(&call.bucket, id, &numbers)?;
        let etag = format!("{}-{}", sigv4::hex(&digests.finalize()), numbers.len());
        self.store
            .put(&call.bucket, &key, file, etag.clone(), meta)?;
        self.store.abort_upload(&call.bucket, id)?;
        ok(format!(
            "<CompleteMultipartUploadResult xmlns=\"{NS}\"><Location>/{}/{}</Location><Bucket>{}</Bucket><Key>{}</Key><ETag>&quot;{etag}&quot;</ETag></CompleteMultipartUploadResult>",
            call.bucket,
            escape(&sigv4::encode(&key, false)),
            call.bucket,
            escape(&key)
        ))
    }

    /// A body to a temporary file: its size, MD5 and SHA-256 checked.
    async fn receive<B>(
        &self,
        call: &Call,
        mut body: B,
    ) -> Result<(tempfile::NamedTempFile, String), Refusal>
    where
        B: Body<Data = Bytes> + Send + Unpin,
        B::Error: std::fmt::Display,
    {
        // The SDKs wrap uploads in chunks to send a checksum at the end.
        let chunked = call
            .header("x-amz-content-sha256")
            .is_some_and(|h| h.starts_with("STREAMING-"))
            || call
                .header("content-encoding")
                .is_some_and(|e| e.contains("aws-chunked"));
        let mut unwrap = Unchunk::default();
        let mut file = self.store.temp(&call.bucket)?;
        let mut md5 = Md5::new();
        let mut sha = sha2::Sha256::new();
        let mut size = 0;
        while let Some(frame) = body.frame().await {
            let frame = frame.map_err(|e| refuse(400, "IncompleteBody", e.to_string()))?;
            let Ok(data) = frame.into_data() else {
                continue;
            };
            let mut plain = Vec::new();
            let data: &[u8] = if chunked {
                unwrap.push(&data, &mut plain).ok_or_else(|| {
                    refuse(400, "InvalidRequest", "The aws-chunked body is malformed.")
                })?;
                &plain
            } else {
                &data
            };
            size += data.len() as u64;
            if size > MAX_FILE {
                return Err(refuse(
                    400,
                    "EntityTooLarge",
                    "A single upload goes up to 5 GiB; larger files are sent in parts.",
                ));
            }
            md5.update(data);
            sha.update(data);
            file.write_all(data)?;
        }
        if chunked && !unwrap.done {
            return Err(refuse(400, "IncompleteBody", "The body ended early."));
        }
        let md5 = md5.finalize();
        if let Some(expected) = call.header("content-md5")
            && base64::engine::general_purpose::STANDARD.encode(md5) != expected
        {
            return Err(refuse(
                400,
                "BadDigest",
                "The Content-MD5 you specified did not match what we received.",
            ));
        }
        if let Some(expected) = &call.payload
            && sigv4::hex(&sha.finalize()) != *expected
        {
            return Err(refuse(
                400,
                "XAmzContentSHA256Mismatch",
                "The provided 'x-amz-content-sha256' header does not match what was computed.",
            ));
        }
        Ok((file, sigv4::hex(&md5)))
    }

    /// `POST /bucket` from an HTML form, with a signed policy.
    async fn form<B>(&self, call: &mut Call, body: B) -> Reply
    where
        B: Body<Data = Bytes> + Send + Unpin,
        B::Error: std::fmt::Display,
    {
        let bad = |why: &str| refuse(400, "MalformedPOSTRequest", why.to_string());
        let boundary = call
            .header("content-type")
            .and_then(|t| t.split("boundary=").nth(1))
            .map(|b| {
                b.split(';')
                    .next()
                    .unwrap_or(b)
                    .trim_matches('"')
                    .to_string()
            })
            .ok_or_else(|| bad("The form has no boundary."))?;
        let raw = collect(body, MAX_FORM).await?;
        let (mut fields, file) =
            crate::form::parse(&raw, &boundary).ok_or_else(|| bad("The form can't be read."))?;
        let file =
            file.ok_or_else(|| bad("POST requires a field named `file`, after the others."))?;
        if let Some(key) = fields.get_mut("key") {
            *key = key.replace("${filename}", &file.name);
        }
        fields.insert("bucket".into(), call.bucket.clone());
        let field = |name: &str| {
            fields
                .get(name)
                .cloned()
                .ok_or_else(|| bad(&format!("The form has no `{name}` field.")))
        };
        call.key = field("key")?;
        let policy = field("policy")?;
        let (access_key, scope) = sigv4::parse_credential(&field("x-amz-credential")?)
            .ok_or_else(|| bad("x-amz-credential is malformed."))?;
        let account = self.account(&access_key)?;
        if !scope.verify(&account.secret, &policy, &field("x-amz-signature")?) {
            return Err(refuse(
                403,
                "SignatureDoesNotMatch",
                "The policy isn't the one that was signed.",
            ));
        }
        let checked = crate::form::check(&policy, &fields, file.data.len() as u64, now_ms() / 1000);
        checked.map_err(|why| {
            let size = |code: &'static str| {
                let why = why.strip_prefix(code)?.strip_prefix(": ")?;
                Some(refuse(400, code, why.to_string()))
            };
            size("EntityTooSmall")
                .or_else(|| size("EntityTooLarge"))
                .unwrap_or_else(|| refuse(403, "AccessDenied", why.clone()))
        })?;
        call.site = Some(account.site);
        self.authorize(call)?;
        if call.key.is_empty() || call.key.len() > 1024 {
            return Err(bad("The key is empty or too long."));
        }
        let mut data = self.store.temp(&call.bucket)?;
        data.write_all(file.data)?;
        let etag = sigv4::hex(&Md5::digest(file.data));
        let meta = Meta {
            content_type: fields.get("content-type").cloned(),
            public: fields
                .get("acl")
                .is_some_and(|a| a.starts_with("public-read")),
            headers: fields
                .iter()
                .filter(|(k, _)| kept(k))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        };
        self.store
            .put(&call.bucket, &call.key, data, etag.clone(), meta)?;
        let status = fields
            .get("success_action_status")
            .and_then(|s| s.parse().ok())
            .filter(|s| [200, 201, 204].contains(s))
            .unwrap_or(204);
        let location = format!("/{}/{}", call.bucket, sigv4::encode(&call.key, false));
        let mut out = if status == 201 {
            document(
                StatusCode::CREATED,
                format!(
                    "<PostResponse><Location>{}</Location><Bucket>{}</Bucket><Key>{}</Key><ETag>&quot;{etag}&quot;</ETag></PostResponse>",
                    escape(&location),
                    call.bucket,
                    escape(&call.key)
                ),
            )
        } else {
            empty(status)
        };
        if let Some(url) = fields.get("success_action_redirect") {
            *out.status_mut() = StatusCode::SEE_OTHER;
            set(&mut out, "location", url);
        } else {
            set(&mut out, "location", &location);
        }
        set(&mut out, "etag", &format!("\"{etag}\""));
        Ok(out)
    }
}

const NS: &str = "http://s3.amazonaws.com/doc/2006-03-01/";

fn unknown() -> Refusal {
    refuse(
        501,
        "NotImplemented",
        "LocDev's storage doesn't have this operation; the real service does.",
    )
}

fn no_upload() -> Refusal {
    refuse(
        404,
        "NoSuchUpload",
        "The specified multipart upload does not exist.",
    )
}

fn grant(grantee: &str, permission: &str) -> String {
    format!("<Grant>{grantee}<Permission>{permission}</Permission></Grant>")
}

fn refusal(call: &Call, e: Refusal) -> Out {
    if call.method == Method::HEAD {
        let mut out = empty(200);
        *out.status_mut() = e.status;
        return out;
    }
    let resource = format!("/{}/{}", call.bucket, call.key);
    document(
        e.status,
        format!(
            "<Error><Code>{}</Code><Message>{}</Message><Resource>{}</Resource><RequestId>locdev</RequestId></Error>",
            e.code,
            escape(&e.message),
            escape(&resource)
        ),
    )
}

/// Headers of an upload that come back with the file.
fn kept(name: &str) -> bool {
    name.starts_with("x-amz-meta-")
        || matches!(
            name,
            "cache-control"
                | "content-disposition"
                | "content-encoding"
                | "content-language"
                | "expires"
        )
}

/// The `x-amz-acl` header, or a policy document that lets everyone read.
fn public(call: &Call) -> bool {
    call.header("x-amz-acl")
        .or(call.param("x-amz-acl"))
        .is_some_and(|acl| acl.starts_with("public-read"))
}

fn meta(call: &Call) -> Meta {
    let mut headers = BTreeMap::new();
    for (name, value) in &call.headers {
        let (name, Ok(value)) = (name.as_str(), value.to_str()) else {
            continue;
        };
        if kept(name) {
            headers.insert(name.to_string(), value.to_string());
        }
    }
    // A signed URL carries the metadata in its query.
    for (name, value) in &call.query {
        let name = name.to_ascii_lowercase();
        if name.starts_with("x-amz-meta-") {
            headers.insert(name, value.clone());
        }
    }
    // `aws-chunked` is how it travelled, not how it is stored.
    if let Some(encoding) = headers.remove("content-encoding") {
        let real: Vec<&str> = encoding
            .split(',')
            .map(str::trim)
            .filter(|e| !e.is_empty() && *e != "aws-chunked")
            .collect();
        if !real.is_empty() {
            headers.insert("content-encoding".into(), real.join(","));
        }
    }
    Meta {
        content_type: call.header("content-type").map(Into::into),
        headers,
        public: public(call),
    }
}

fn describe(out: &mut Out, object: &Object) {
    set(out, "content-type", &object.content_type);
    for (name, value) in &object.headers {
        set(out, name, value);
    }
    set(out, "etag", &format!("\"{}\"", object.etag));
    let modified = std::time::UNIX_EPOCH + std::time::Duration::from_millis(object.modified);
    set(out, "last-modified", &httpdate::fmt_http_date(modified));
    set(out, "accept-ranges", "bytes");
    // The app's own pages are on this machine too: a file is never guessed to be one.
    set(out, "x-content-type-options", "nosniff");
}

/// First and last byte of `0-99`, `100-`, `-5`.
fn span(range: &str, size: u64) -> Option<(u64, u64)> {
    let (from, to) = range.split_once('-')?;
    let last = size.checked_sub(1)?;
    let (from, to) = match (from, to) {
        ("", n) => (
            size.saturating_sub(n.parse().ok().filter(|n| *n > 0)?),
            last,
        ),
        (n, "") => (n.parse().ok()?, last),
        (a, b) => (a.parse().ok()?, b.parse::<u64>().ok()?.min(last)),
    };
    (from <= to).then_some((from, to))
}

fn stream(mut file: std::fs::File, mut left: u64) -> BoxBody<Bytes, std::io::Error> {
    let (send, receive) = mpsc::channel(4);
    tokio::task::spawn_blocking(move || {
        while left > 0 {
            let mut buffer = vec![0; CHUNK.min(left as usize)];
            let read = file.read_exact(&mut buffer);
            left -= buffer.len() as u64;
            let failed = read.is_err();
            let frame = read.map(|_| Frame::data(Bytes::from(buffer)));
            if send.blocking_send(frame).is_err() || failed {
                break;
            }
        }
    });
    BodyExt::boxed(StreamBody::new(Receiver(receive)))
}

struct Receiver(mpsc::Receiver<std::io::Result<Frame<Bytes>>>);

impl futures_util::Stream for Receiver {
    type Item = std::io::Result<Frame<Bytes>>;
    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        self.0.poll_recv(cx)
    }
}

async fn collect<B>(mut body: B, limit: usize) -> Result<Vec<u8>, Refusal>
where
    B: Body<Data = Bytes> + Send + Unpin,
    B::Error: std::fmt::Display,
{
    let mut out = Vec::new();
    while let Some(frame) = body.frame().await {
        let frame = frame.map_err(|e| refuse(400, "IncompleteBody", e.to_string()))?;
        if let Ok(data) = frame.into_data() {
            if out.len() + data.len() > limit {
                return Err(refuse(
                    400,
                    "MaxMessageLengthExceeded",
                    "Your request was too big.",
                ));
            }
            out.extend_from_slice(&data);
        }
    }
    Ok(out)
}

/// Undoes `aws-chunked`: `size[;chunk-signature=…]\r\n<bytes>\r\n`, then trailers.
#[derive(Default)]
struct Unchunk {
    line: Vec<u8>,
    /// Bytes left of the current chunk.
    left: u64,
    /// The line break that follows a chunk.
    after: bool,
    done: bool,
}

impl Unchunk {
    fn push(&mut self, mut data: &[u8], out: &mut Vec<u8>) -> Option<()> {
        while !data.is_empty() && !self.done {
            if self.left > 0 {
                let n = data.len().min(self.left.min(usize::MAX as u64) as usize);
                out.extend_from_slice(&data[..n]);
                data = &data[n..];
                self.left -= n as u64;
                self.after = self.left == 0;
                continue;
            }
            let end = data.iter().position(|b| *b == b'\n');
            let n = end.map_or(data.len(), |e| e + 1);
            self.line.extend_from_slice(&data[..n]);
            data = &data[n..];
            if self.line.len() > 4096 {
                return None;
            }
            if end.is_none() {
                break;
            }
            let line = std::mem::take(&mut self.line);
            let line = std::str::from_utf8(&line).ok()?.trim_end();
            if self.after {
                self.after = false;
                line.is_empty().then_some(())?;
                continue;
            }
            let size = line.split(';').next()?;
            self.left = u64::from_str_radix(size, 16).ok()?;
            // What follows the empty chunk are checksums, already covered by TCP here.
            self.done = self.left == 0;
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks_are_undone_however_they_are_cut() {
        let wire = b"5;chunk-signature=ab\r\nhello\r\n6\r\n world\r\n0\r\nx-amz-checksum-crc32:AAAA\r\n\r\n";
        for size in [1, 2, 3, 7, wire.len()] {
            let mut unwrap = Unchunk::default();
            let mut out = Vec::new();
            for piece in wire.chunks(size) {
                unwrap.push(piece, &mut out).unwrap();
            }
            assert_eq!(out, b"hello world");
            assert!(unwrap.done);
        }
        assert!(
            Unchunk::default()
                .push(b"zz\r\n", &mut Vec::new())
                .is_none()
        );
    }

    struct Two;
    impl Accounts for Two {
        fn find(&self, access_key: &str) -> Option<Account> {
            let site = access_key.strip_prefix(LOCAL_KEY)?;
            Some(Account {
                site: site.into(),
                secret: local_keys(b"root", site).1,
            })
        }
    }

    /// Status of a request without the client's own signature.
    fn plain(method: &str, url: &str, headers: &[(&str, &str)], body: &[u8]) -> u16 {
        let mut request = ureq::http::Request::builder().method(method).uri(url);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .proxy(None)
            .build()
            .into();
        let reply = match body {
            [] => agent.run(request.body(()).unwrap()),
            body => agent.run(request.body(body).unwrap()),
        };
        reply.unwrap().status().as_u16()
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_signed_link_opens_its_file_and_nothing_else() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        for site in ["shop", "blog"] {
            assert!(store.create(site, site).unwrap());
        }
        let server = Arc::new(Server::new(store, Box::new(Two)));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(server.clone().serve(listener));

        tokio::task::spawn_blocking(move || {
            let client = |site: &str| {
                let (key, secret) = local_keys(b"root", site);
                let mut client = crate::provider::local(port, &key, &secret);
                client.app = false;
                client
            };
            let shop = client("shop");
            let file = dir.path().join("photo.png");
            std::fs::write(&file, b"image").unwrap();
            let key = "uploads/a b+ç.png";
            shop.upload("shop", key, &file, "image/png").unwrap();
            let page = shop.list("shop", "uploads/", None, 10).unwrap();
            assert_eq!((page.files[0].key.as_str(), page.files[0].size), (key, 5));
            let read = shop.read("shop", key, 3).unwrap();
            assert_eq!((read.bytes.as_slice(), read.truncated), (&b"ima"[..], true));
            assert_eq!(read.content_type, "image/png");

            // A link works alone, for that file, until it expires.
            let link = shop.url("shop", key, 60, true);
            assert_eq!(plain("GET", &link, &[], b""), 200);
            assert_eq!(plain("PUT", &link, &[], b"other"), 403);
            assert_eq!(
                plain("GET", &link.replace("uploads/a", "uploads/b"), &[], b""),
                403
            );
            assert_eq!(plain("GET", link.split('?').next().unwrap(), &[], b""), 403);

            // What the kit signs: the type and the size too.
            let put = |at: u64, expires: u64| {
                let host = format!("127.0.0.1:{port}");
                let path = "/shop/uploads/new.png";
                let signed = [
                    ("content-length".into(), "5".into()),
                    ("content-type".into(), "image/png".into()),
                    ("host".into(), host.clone()),
                ];
                let query = shop.signer.presign("PUT", path, &[], &signed, expires, at);
                format!("http://{host}{path}?{query}")
            };
            let now = now_ms() / 1000;
            let png = [("content-type", "image/png")];
            let url = put(now, 60);
            assert_eq!(
                plain("PUT", &url, &[("content-type", "text/html")], b"hello"),
                403
            );
            assert_eq!(plain("PUT", &url, &png, b"longer than that"), 403);
            assert_eq!(plain("PUT", &url, &png, b"hello"), 200);
            assert_eq!(plain("PUT", &put(now - 100, 60), &png, b"hello"), 403);

            // Another site's keys don't open it, and wrong ones say so.
            let refused = client("blog").list("shop", "", None, 10).unwrap_err();
            assert!(refused.contains("permission"), "{refused}");
            let mut wrong = client("shop");
            wrong.signer.secret = "guess".into();
            let refused = wrong.list("shop", "", None, 10).unwrap_err();
            assert!(refused.contains("secret access key is wrong"), "{refused}");

            shop.delete("shop", key).unwrap();
            assert_eq!(plain("GET", &link, &[], b""), 404);
        })
        .await
        .unwrap();
        let log = server.requests(Some("shop"));
        assert!(
            log.iter()
                .any(|r| r.status == 403
                    && r.error.as_deref().is_some_and(|e| e.contains("expired")))
        );
        assert!(
            server
                .requests(Some("blog"))
                .iter()
                .all(|r| r.bucket == "shop")
        );
    }

    #[test]
    fn ranges() {
        assert_eq!(span("0-3", 10), Some((0, 3)));
        assert_eq!(span("5-", 10), Some((5, 9)));
        assert_eq!(span("-4", 10), Some((6, 9)));
        assert_eq!(span("2-99", 10), Some((2, 9)));
        assert_eq!(span("10-", 10), None);
        assert_eq!(span("-0", 10), None);
        assert_eq!(span("0-", 0), None);
    }
}
