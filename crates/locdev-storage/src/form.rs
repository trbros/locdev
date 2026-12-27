//! Uploads from an HTML form: `multipart/form-data` with a signed policy.
//! <https://docs.aws.amazon.com/AmazonS3/latest/API/sigv4-HTTPPOSTConstructPolicy.html>

use std::collections::BTreeMap;

use base64::Engine;
use serde_json::Value;

use crate::sigv4::parse_date;

pub struct Upload<'a> {
    pub name: String,
    pub data: &'a [u8],
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// The fields before the file (names in lowercase) and the file. Like S3,
/// what comes after the file is ignored.
pub fn parse<'a>(
    raw: &'a [u8],
    boundary: &str,
) -> Option<(BTreeMap<String, String>, Option<Upload<'a>>)> {
    let mut fields = BTreeMap::new();
    let first = format!("--{boundary}");
    let next = format!("\r\n--{boundary}");
    let mut rest = &raw[find(raw, first.as_bytes())? + first.len()..];
    while !rest.starts_with(b"--") {
        rest = rest.strip_prefix(b"\r\n")?;
        let head = find(rest, b"\r\n\r\n")?;
        let headers = std::str::from_utf8(&rest[..head]).ok()?;
        rest = &rest[head + 4..];
        let end = find(rest, next.as_bytes())?;
        let disposition = headers
            .lines()
            .find(|l| l.to_ascii_lowercase().starts_with("content-disposition:"))?;
        let attribute = |name: &str| {
            let start = disposition.find(&format!("; {name}=\""))? + name.len() + 4;
            let end = disposition[start..].find('"')? + start;
            Some(disposition[start..end].to_string())
        };
        let name = attribute("name")?.to_ascii_lowercase();
        if name == "file" {
            let file = attribute("filename").unwrap_or_default();
            let file = file.rsplit(['/', '\\']).next().unwrap_or("").to_string();
            let data = &rest[..end];
            return Some((fields, Some(Upload { name: file, data })));
        }
        fields.insert(name, String::from_utf8(rest[..end].to_vec()).ok()?);
        rest = &rest[end + next.len()..];
    }
    Some((fields, None))
}

/// Whether the form does what the policy allows, and says why not.
pub fn check(
    policy: &str,
    fields: &BTreeMap<String, String>,
    size: u64,
    now: u64,
) -> Result<(), String> {
    let policy: Value = base64::engine::general_purpose::STANDARD
        .decode(policy)
        .ok()
        .and_then(|raw| serde_json::from_slice(&raw).ok())
        .ok_or("Invalid according to Policy: it isn't JSON in base64")?;
    let expires = policy["expiration"].as_str().and_then(parse_date);
    if expires.is_none_or(|e| now > e) {
        return Err("Invalid according to Policy: Policy expired.".into());
    }
    let mut covered = vec!["policy", "x-amz-signature", "bucket"];
    let conditions = policy["conditions"].as_array();
    let conditions = conditions.ok_or("Invalid according to Policy: it has no conditions")?;
    let failed = |c: &Value| format!("Invalid according to Policy: Policy Condition failed: {c}");
    let text = |v: &Value| match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    let field = |name: &str| fields.get(name).map(String::as_str).unwrap_or("");
    let mut names = Vec::new();
    for condition in conditions {
        match condition {
            Value::Object(pairs) => {
                for (name, value) in pairs {
                    let name = name.to_ascii_lowercase();
                    if field(&name) != text(value) {
                        return Err(failed(condition));
                    }
                    names.push(name);
                }
            }
            Value::Array(parts) if parts.len() == 3 => {
                let kind = text(&parts[0]).to_ascii_lowercase();
                if kind == "content-length-range" {
                    let number = |v: &Value| v.as_u64().or(text(v).parse().ok());
                    if size < number(&parts[1]).unwrap_or(0) {
                        return Err(
                            "EntityTooSmall: the file is smaller than the policy allows".into()
                        );
                    }
                    if size > number(&parts[2]).unwrap_or(u64::MAX) {
                        return Err(
                            "EntityTooLarge: the file is larger than the policy allows".into()
                        );
                    }
                    continue;
                }
                let name = text(&parts[1]).trim_start_matches('$').to_ascii_lowercase();
                let wanted = text(&parts[2]);
                let ok = match kind.as_str() {
                    "eq" => field(&name) == wanted,
                    "starts-with" => field(&name).starts_with(&wanted),
                    _ => false,
                };
                if !ok {
                    return Err(failed(condition));
                }
                names.push(name);
            }
            _ => return Err(failed(condition)),
        }
    }
    covered.extend(names.iter().map(String::as_str));
    match fields
        .keys()
        .find(|k| !covered.contains(&k.as_str()) && !k.starts_with("x-ignore-"))
    {
        Some(extra) => Err(format!(
            "Invalid according to Policy: Extra input fields: {extra}"
        )),
        None => Ok(()),
    }
}
