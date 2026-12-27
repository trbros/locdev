//! AWS Signature Version 4, both ways: checking what an app signed and
//! signing LocDev's own requests to a real service.
//! <https://docs.aws.amazon.com/AmazonS3/latest/API/sig-v4-authenticating-requests.html>

use ring::hmac;
use sha2::{Digest, Sha256};

pub const UNSIGNED: &str = "UNSIGNED-PAYLOAD";
/// Seven days, the longest S3 accepts.
pub const MAX_EXPIRES: u64 = 604_800;

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn mac(key: &[u8], message: &str) -> Vec<u8> {
    let key = hmac::Key::new(hmac::HMAC_SHA256, key);
    hmac::sign(&key, message.as_bytes()).as_ref().to_vec()
}

/// Percent-encoding as SigV4 asks: everything but unreserved characters.
pub fn encode(text: &str, slash: bool) -> String {
    let mut out = String::with_capacity(text.len());
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(b as char)
            }
            b'/' if !slash => out.push('/'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// `None` when it isn't valid percent-encoded UTF-8.
pub fn decode(text: &str) -> Option<String> {
    let mut out = Vec::with_capacity(text.len());
    let mut bytes = text.bytes();
    while let Some(b) = bytes.next() {
        if b == b'%' {
            let hi = (bytes.next()? as char).to_digit(16)?;
            let lo = (bytes.next()? as char).to_digit(16)?;
            out.push((hi * 16 + lo) as u8);
        } else {
            out.push(b);
        }
    }
    String::from_utf8(out).ok()
}

pub fn parse_query(raw: &str) -> Option<Vec<(String, String)>> {
    raw.split('&')
        .filter(|p| !p.is_empty())
        .map(|pair| {
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            Some((decode(k)?, decode(v)?))
        })
        .collect()
}

/// Unix seconds to `20261227T101500Z`.
pub fn amz_date(secs: u64) -> String {
    let (y, m, d) = civil(secs / 86_400);
    let s = secs % 86_400;
    format!(
        "{y:04}{m:02}{d:02}T{:02}{:02}{:02}Z",
        s / 3600,
        s / 60 % 60,
        s % 60
    )
}

/// `2026-12-27T10:15:00.000Z`, as S3's XML has it.
pub fn iso_date(ms: u64) -> String {
    let a = amz_date(ms / 1000);
    format!(
        "{}-{}-{}T{}:{}:{}.{:03}Z",
        &a[..4],
        &a[4..6],
        &a[6..8],
        &a[9..11],
        &a[11..13],
        &a[13..15],
        ms % 1000
    )
}

/// Days since 1970 to a date (Howard Hinnant's `civil_from_days`).
fn civil(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + u64::from(m <= 2);
    (y, m, doy - (153 * mp + 2) / 5 + 1)
}

fn days(y: u64, m: u64, d: u64) -> u64 {
    let y = if m <= 2 { y - 1 } else { y };
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let yoe = y % 400;
    y / 400 * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// `20261227T101500Z`, or the same with separators, to Unix seconds.
pub fn parse_date(text: &str) -> Option<u64> {
    let digits: String = text
        .split('.')
        .next()?
        .chars()
        .filter(char::is_ascii_digit)
        .collect();
    if digits.len() != 14 {
        return None;
    }
    let n = |a: usize, b: usize| digits[a..b].parse::<u64>().ok();
    let (y, m, d) = (n(0, 4)?, n(4, 6)?, n(6, 8)?);
    if y < 1970 || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some(days(y, m, d) * 86_400 + n(8, 10)? * 3600 + n(10, 12)? * 60 + n(12, 14)?)
}

/// `date/region/service/aws4_request`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scope {
    pub date: String,
    pub region: String,
    pub service: String,
}

impl Scope {
    fn text(&self) -> String {
        format!(
            "{}/{}/{}/aws4_request",
            self.date, self.region, self.service
        )
    }

    pub fn key(&self, secret: &str) -> Vec<u8> {
        let date = mac(format!("AWS4{secret}").as_bytes(), &self.date);
        let region = mac(&date, &self.region);
        let service = mac(&region, &self.service);
        mac(&service, "aws4_request")
    }

    pub fn sign(&self, secret: &str, text: &str) -> String {
        hex(&mac(&self.key(secret), text))
    }

    /// Compares in constant time.
    pub fn verify(&self, secret: &str, text: &str, signature: &str) -> bool {
        let expected = self.sign(secret, text);
        expected.len() == signature.len()
            && expected
                .bytes()
                .zip(signature.bytes())
                .fold(0, |acc, (a, b)| acc | (a ^ b))
                == 0
    }
}

/// `KEY/20261227/us-east-1/s3/aws4_request`; the key may have slashes.
pub fn parse_credential(text: &str) -> Option<(String, Scope)> {
    let mut parts = text.rsplitn(5, '/');
    if parts.next()? != "aws4_request" {
        return None;
    }
    let service = parts.next()?.to_string();
    let region = parts.next()?.to_string();
    let date = parts.next()?.to_string();
    let key = parts.next()?.to_string();
    Some((
        key,
        Scope {
            date,
            region,
            service,
        },
    ))
}

pub struct Canonical<'a> {
    pub method: &'a str,
    /// Decoded.
    pub path: &'a str,
    /// Decoded, without `X-Amz-Signature`.
    pub query: &'a [(String, String)],
    /// Lowercase name and value, only the signed ones, sorted.
    pub headers: &'a [(String, String)],
    pub payload: &'a str,
}

impl Canonical<'_> {
    pub fn signed_headers(&self) -> String {
        let names: Vec<&str> = self.headers.iter().map(|(k, _)| k.as_str()).collect();
        names.join(";")
    }

    pub fn query_string(&self) -> String {
        let mut pairs: Vec<(String, String)> = self
            .query
            .iter()
            .map(|(k, v)| (encode(k, true), encode(v, true)))
            .collect();
        pairs.sort();
        let pairs: Vec<String> = pairs.into_iter().map(|(k, v)| format!("{k}={v}")).collect();
        pairs.join("&")
    }

    pub fn string_to_sign(&self, date: &str, scope: &Scope) -> String {
        let headers: String = self
            .headers
            .iter()
            .map(|(k, v)| {
                let v = v.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
                format!("{k}:{v}\n")
            })
            .collect();
        let request = format!(
            "{}\n{}\n{}\n{headers}\n{}\n{}",
            self.method,
            encode(self.path, false),
            self.query_string(),
            self.signed_headers(),
            self.payload
        );
        format!(
            "AWS4-HMAC-SHA256\n{date}\n{}\n{}",
            scope.text(),
            sha256_hex(request.as_bytes())
        )
    }
}

/// An account that signs: LocDev's own requests, and links for the user.
#[derive(Clone)]
pub struct Signer {
    pub access_key: String,
    pub secret: String,
    pub region: String,
}

impl Signer {
    fn scope(&self, date: &str) -> Scope {
        Scope {
            date: date[..8].to_string(),
            region: self.region.clone(),
            service: "s3".into(),
        }
    }

    /// The headers of a signed request, `Authorization` included.
    pub fn headers(
        &self,
        method: &str,
        host: &str,
        path: &str,
        query: &[(String, String)],
        payload: &str,
        now: u64,
    ) -> Vec<(String, String)> {
        let date = amz_date(now);
        let scope = self.scope(&date);
        let headers: Vec<(String, String)> = vec![
            ("host".into(), host.into()),
            ("x-amz-content-sha256".into(), payload.into()),
            ("x-amz-date".into(), date.clone()),
        ];
        let canonical = Canonical {
            method,
            path,
            query,
            headers: &headers,
            payload,
        };
        let signature = scope.sign(&self.secret, &canonical.string_to_sign(&date, &scope));
        let authorization = format!(
            "AWS4-HMAC-SHA256 Credential={}/{}, SignedHeaders={}, Signature={signature}",
            self.access_key,
            scope.text(),
            canonical.signed_headers()
        );
        let mut out: Vec<(String, String)> = headers.into_iter().skip(1).collect();
        out.push(("authorization".into(), authorization));
        out
    }

    /// The query string of a URL that works on its own until it expires.
    /// `headers` (lowercase, in order, `host` among them) are signed too: the
    /// request has to send the same ones.
    pub fn presign(
        &self,
        method: &str,
        path: &str,
        extra: &[(String, String)],
        headers: &[(String, String)],
        expires: u64,
        now: u64,
    ) -> String {
        let date = amz_date(now);
        let scope = self.scope(&date);
        let names: Vec<&str> = headers.iter().map(|(k, _)| k.as_str()).collect();
        let mut query = extra.to_vec();
        for (k, v) in [
            ("X-Amz-Algorithm", "AWS4-HMAC-SHA256".to_string()),
            (
                "X-Amz-Credential",
                format!("{}/{}", self.access_key, scope.text()),
            ),
            ("X-Amz-Date", date.clone()),
            ("X-Amz-Expires", expires.clamp(1, MAX_EXPIRES).to_string()),
            ("X-Amz-SignedHeaders", names.join(";")),
        ] {
            query.push((k.into(), v));
        }
        let canonical = Canonical {
            method,
            path,
            query: &query,
            headers,
            payload: UNSIGNED,
        };
        let signature = scope.sign(&self.secret, &canonical.string_to_sign(&date, &scope));
        format!("{}&X-Amz-Signature={signature}", canonical.query_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aws() -> Signer {
        Signer {
            access_key: "AKIAIOSFODNN7EXAMPLE".into(),
            secret: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".into(),
            region: "us-east-1".into(),
        }
    }

    /// The example of AWS's own documentation (sigv4-query-string-auth).
    #[test]
    fn signs_like_the_aws_example() {
        let now = parse_date("20130524T000000Z").unwrap();
        let query = aws().presign(
            "GET",
            "/test.txt",
            &[],
            &[("host".into(), "examplebucket.s3.amazonaws.com".into())],
            86_400,
            now,
        );
        assert!(
            query.ends_with(
                "X-Amz-Signature=aeeed9bbccd4d02ee5c0109b86d86835f995330da4c265957d157751f604d404"
            ),
            "{query}"
        );
    }

    #[test]
    fn dates_go_both_ways() {
        for text in ["19700101T000000Z", "20240229T235959Z", "20261227T101500Z"] {
            assert_eq!(amz_date(parse_date(text).unwrap()), text);
        }
        assert_eq!(
            parse_date("2026-12-27T10:15:00.000Z"),
            parse_date("20261227T101500Z")
        );
        assert_eq!(iso_date(1_369_353_600_123), "2013-05-24T00:00:00.123Z");
        assert_eq!(parse_date("20261327T101500Z"), None);
    }

    #[test]
    fn encoding_keeps_only_unreserved_characters() {
        assert_eq!(encode("a b/ç+~.txt", false), "a%20b/%C3%A7%2B~.txt");
        assert_eq!(decode("a%20b/%C3%A7%2B~.txt").unwrap(), "a b/ç+~.txt");
        assert_eq!(decode("%zz"), None);
    }
}
