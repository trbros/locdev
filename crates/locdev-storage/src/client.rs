//! A small S3 client, for the app's file browser: the same requests to
//! LocDev's server and to a real service.

use std::io::Read;
use std::path::Path;
use std::time::Duration;

use locdev_core::model::now_ms;
use locdev_core::storage::{StoragePage, StoredFile};

use crate::sigv4::{self, Signer, UNSIGNED, encode, parse_date};
use crate::xml;

pub struct Client {
    pub endpoint: String,
    pub signer: Signer,
    /// Marks LocDev's own requests to its own server.
    pub app: bool,
}

pub struct Content {
    pub content_type: String,
    pub bytes: Vec<u8>,
    /// The file goes on.
    pub truncated: bool,
}

const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .root_certs(ureq::tls::RootCerts::PlatformVerifier)
                .build(),
        )
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(60)))
        // Keys and signatures go only to the host the user configured.
        .max_redirects(0)
        .http_status_as_error(false)
        .user_agent(concat!("locdev/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

type Reply = ureq::http::Response<ureq::Body>;

/// What went wrong, in words, with the service's own code.
fn explain(status: u16, body: &str) -> String {
    let code = xml::text(body, "Code").unwrap_or_default();
    let message = xml::text(body, "Message").unwrap_or_default();
    let hint = match code.as_str() {
        "InvalidAccessKeyId" => "the access key ID isn't one of this account",
        "SignatureDoesNotMatch" => "the secret access key is wrong",
        "AccessDenied" => "the key doesn't have permission for this",
        "NoSuchBucket" => "the bucket doesn't exist in this account and region",
        "PermanentRedirect" | "AuthorizationHeaderMalformed" => "the bucket is in another region",
        "RequestTimeTooSkewed" => "this computer's clock is wrong",
        _ => "",
    };
    match (hint, code.is_empty()) {
        ("", true) => format!("the service answered HTTP {status}"),
        ("", false) => format!("{code}: {message}"),
        (hint, _) => format!("{hint} ({code}: {message})"),
    }
}

impl Client {
    /// Host for the signature, and the path the endpoint may have.
    fn base(&self) -> (&str, &str) {
        let rest = self
            .endpoint
            .split_once("://")
            .map_or(self.endpoint.as_str(), |(_, r)| r);
        match rest.find('/') {
            Some(at) => (&rest[..at], &rest[at..]),
            None => (rest, ""),
        }
    }

    fn path(&self, bucket: &str, key: &str) -> String {
        let (_, prefix) = self.base();
        match key {
            "" => format!("{prefix}/{bucket}"),
            key => format!("{prefix}/{bucket}/{key}"),
        }
    }

    fn address(&self, path: &str, query: &str) -> String {
        let (host, _) = self.base();
        let scheme = self.endpoint.split("://").next().unwrap_or("https");
        let mark = if query.is_empty() { "" } else { "?" };
        format!("{scheme}://{host}{}{mark}{query}", encode(path, false))
    }

    fn call(
        &self,
        method: &str,
        path: &str,
        query: &[(String, String)],
        extra: &[(&str, String)],
        body: Option<std::fs::File>,
    ) -> Result<Reply, String> {
        let (host, _) = self.base();
        let payload = if body.is_some() { UNSIGNED } else { EMPTY };
        let signed = self
            .signer
            .headers(method, host, path, query, payload, now_ms() / 1000);
        let string = sigv4::Canonical {
            method,
            path,
            query,
            headers: &[],
            payload,
        }
        .query_string();
        let mut request = ureq::http::Request::builder()
            .method(method)
            .uri(self.address(path, &string));
        for (name, value) in &signed {
            request = request.header(name, value);
        }
        for (name, value) in extra {
            request = request.header(*name, value);
        }
        if self.app {
            request = request.header("x-locdev-app", "1");
        }
        let failed = |e: String| format!("{host}: {e}");
        let agent = agent();
        let mut reply = match body {
            Some(file) => {
                let size = file.metadata().map_err(|e| e.to_string())?.len();
                let request = request
                    .header("content-length", size)
                    .body(ureq::SendBody::from_owned_reader(file))
                    .map_err(|e| failed(e.to_string()))?;
                agent.run(request)
            }
            None => {
                let request = request.body(()).map_err(|e| failed(e.to_string()))?;
                agent.run(request)
            }
        }
        .map_err(|e| failed(e.to_string()))?;
        let status = reply.status().as_u16();
        if (200..300).contains(&status) {
            return Ok(reply);
        }
        let text = reply
            .body_mut()
            .with_config()
            .limit(64 * 1024)
            .read_to_string()
            .unwrap_or_default();
        Err(explain(status, &text))
    }

    /// One folder's worth of files.
    pub fn list(
        &self,
        bucket: &str,
        prefix: &str,
        next: Option<&str>,
        limit: u32,
    ) -> Result<StoragePage, String> {
        let mut query: Vec<(String, String)> = [
            ("list-type", "2"),
            ("delimiter", "/"),
            ("encoding-type", "url"),
            ("prefix", prefix),
            ("max-keys", &limit.to_string()),
        ]
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        if let Some(next) = next {
            query.push(("continuation-token".into(), next.into()));
        }
        let mut reply = self.call("GET", &self.path(bucket, ""), &query, &[], None)?;
        let text = reply
            .body_mut()
            .with_config()
            .limit(16 * 1024 * 1024)
            .read_to_string()
            .map_err(|e| e.to_string())?;
        // Not every service honours `encoding-type`.
        let encoded = xml::text(&text, "EncodingType").as_deref() == Some("url");
        let name = |raw: String| match encoded {
            true => sigv4::decode(&raw.replace('+', " ")).unwrap_or(raw),
            false => raw,
        };
        let folders = xml::blocks(&text, "CommonPrefixes")
            .iter()
            .filter_map(|p| xml::text(p, "Prefix").map(name))
            .collect();
        let files = xml::blocks(&text, "Contents")
            .iter()
            .filter_map(|f| {
                Some(StoredFile {
                    key: name(xml::text(f, "Key")?),
                    size: xml::text(f, "Size")?.parse().ok()?,
                    modified: parse_date(&xml::text(f, "LastModified")?)? * 1000,
                    content_type: None,
                })
            })
            .collect();
        Ok(StoragePage {
            folders,
            files,
            next: xml::text(&text, "NextContinuationToken"),
        })
    }

    /// The first `limit` bytes of a file, for a preview.
    pub fn read(&self, bucket: &str, key: &str, limit: u64) -> Result<Content, String> {
        let mut reply = self.call("GET", &self.path(bucket, key), &[], &[], None)?;
        let content_type = reply
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("application/octet-stream")
            .to_string();
        let mut bytes = Vec::new();
        reply
            .body_mut()
            .as_reader()
            .take(limit + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        let truncated = bytes.len() as u64 > limit;
        bytes.truncate(limit as usize);
        Ok(Content {
            content_type,
            bytes,
            truncated,
        })
    }

    pub fn upload(
        &self,
        bucket: &str,
        key: &str,
        file: &Path,
        content_type: &str,
    ) -> Result<(), String> {
        let opened = std::fs::File::open(file).map_err(|e| format!("{}: {e}", file.display()))?;
        let kind = [("content-type", content_type.to_string())];
        self.call("PUT", &self.path(bucket, key), &[], &kind, Some(opened))
            .map(drop)
    }

    pub fn delete(&self, bucket: &str, key: &str) -> Result<(), String> {
        self.call("DELETE", &self.path(bucket, key), &[], &[], None)
            .map(drop)
    }

    /// A link that works on its own for `expires` seconds.
    pub fn url(&self, bucket: &str, key: &str, expires: u64, download: bool) -> String {
        let (host, _) = self.base();
        let path = self.path(bucket, key);
        let name: String = key
            .rsplit('/')
            .next()
            .unwrap_or("file")
            .chars()
            .map(|c| {
                if c.is_ascii_graphic() && c != '"' && c != '\\' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let extra: Vec<(String, String)> = download
            .then(|| {
                (
                    "response-content-disposition".into(),
                    format!("attachment; filename=\"{name}\""),
                )
            })
            .into_iter()
            .collect();
        let signed = [("host".to_string(), host.to_string())];
        let query = self
            .signer
            .presign("GET", &path, &extra, &signed, expires, now_ms() / 1000);
        self.address(&path, &query)
    }
}
