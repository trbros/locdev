//! The services a site can use for real: where each one answers and the
//! environment its official SDK reads.
//!
//! Addresses from each provider's documentation, checked on 2026-12-27.

use locdev_core::storage::{
    StorageConnection, StorageProvider as P, StorageProviderInfo, StorageVar,
};

use crate::client::Client;
use crate::sigv4::Signer;

pub fn info(provider: P) -> StorageProviderInfo {
    let (help, docs) = match provider {
        P::Aws => (
            "In IAM, create a user with an access key and a policy for this bucket only: s3:ListBucket, s3:GetObject, s3:PutObject and s3:DeleteObject.",
            "https://docs.aws.amazon.com/IAM/latest/UserGuide/id_credentials_access-keys.html",
        ),
        P::R2 => (
            "In R2 → Manage API tokens, create a token with Object Read & Write for this bucket. The account ID is on the same page.",
            "https://developers.cloudflare.com/r2/api/tokens/",
        ),
        P::Spaces => (
            "In Spaces Object Storage → Access Keys, create a key with Read/Write/Delete for this bucket. The region is the bucket's, like nyc3.",
            "https://docs.digitalocean.com/products/spaces/how-to/manage-access/",
        ),
        P::B2 => (
            "In Application Keys, create a key for this bucket with read and write. The region is in the bucket's endpoint, like us-west-004.",
            "https://www.backblaze.com/docs/cloud-storage-call-the-s3-compatible-api",
        ),
        P::Wasabi => (
            "In Access Keys, create a key for a sub-user whose policy covers this bucket. The region is the bucket's.",
            "https://docs.wasabi.com/docs/creating-a-new-access-key",
        ),
        P::Supabase => (
            "In Storage → Settings, turn on the S3 connection and create an access key. These keys skip Row Level Security: keep them on the server.",
            "https://supabase.com/docs/guides/storage/s3/authentication",
        ),
        P::Custom => (
            "Any service with the S3 API: its address, a region (us-east-1 when it has none) and an access key.",
            "https://docs.aws.amazon.com/AmazonS3/latest/API/Welcome.html",
        ),
    };
    StorageProviderInfo {
        provider,
        label: provider.label().into(),
        help: help.into(),
        docs: docs.into(),
        needs_region: provider != P::R2,
        needs_account: matches!(provider, P::R2 | P::Supabase),
        needs_endpoint: provider == P::Custom,
    }
}

/// Letters, digits, dots and dashes: what may become part of a host name.
fn host_part(what: &str, text: &str) -> Result<(), String> {
    let ok = !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')
        && !text.starts_with(['.', '-']);
    ok.then_some(())
        .ok_or_else(|| format!("`{text}` isn't a valid {what}"))
}

/// Checks and tidies what the user typed.
pub fn check(mut c: StorageConnection) -> Result<StorageConnection, String> {
    for field in [
        &mut c.id,
        &mut c.region,
        &mut c.account,
        &mut c.endpoint,
        &mut c.access_key_id,
    ] {
        *field = field.trim().to_string();
    }
    let slug = !c.id.is_empty()
        && c.id.len() <= 40
        && c.id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if !slug {
        return Err("the name takes lowercase letters, digits and dashes".into());
    }
    let info = info(c.provider);
    if !info.needs_region {
        c.region = "auto".into();
    }
    host_part("region", &c.region)?;
    if info.needs_account {
        host_part("account", &c.account)?;
    } else {
        c.account.clear();
    }
    if info.needs_endpoint {
        c.endpoint = c.endpoint.trim_end_matches('/').to_string();
        let host = c
            .endpoint
            .strip_prefix("https://")
            .or_else(|| c.endpoint.strip_prefix("http://"));
        let ok = host.is_some_and(|h| {
            !h.is_empty()
                && !h.starts_with('/')
                && !h.contains(['@', '?', '#', '%'])
                && !h.contains(char::is_whitespace)
        });
        if !ok {
            return Err("the endpoint is an address like https://s3.example.com".into());
        }
    } else {
        c.endpoint.clear();
    }
    let key = &c.access_key_id;
    if key.is_empty()
        || !key
            .bytes()
            .all(|b| b.is_ascii_graphic() && b != b',' && b != b'/')
    {
        return Err("the access key ID is empty or has characters it can't have".into());
    }
    Ok(c)
}

pub fn endpoint(c: &StorageConnection) -> String {
    let (region, account) = (&c.region, &c.account);
    match c.provider {
        P::Aws if region.starts_with("cn-") => format!("https://s3.{region}.amazonaws.com.cn"),
        P::Aws => format!("https://s3.{region}.amazonaws.com"),
        P::R2 => format!("https://{account}.r2.cloudflarestorage.com"),
        P::Spaces => format!("https://{region}.digitaloceanspaces.com"),
        P::B2 => format!("https://s3.{region}.backblazeb2.com"),
        P::Wasabi => format!("https://s3.{region}.wasabisys.com"),
        P::Supabase => format!("https://{account}.supabase.co/storage/v1/s3"),
        P::Custom => c.endpoint.clone(),
    }
}

/// The region that goes into the signature.
fn signing_region(c: &StorageConnection) -> &str {
    match c.provider {
        // Spaces' region is in its address; its SDK guide signs with this one.
        P::Spaces => "us-east-1",
        _ => &c.region,
    }
}

pub fn client(c: &StorageConnection, secret: &str) -> Client {
    Client {
        endpoint: endpoint(c),
        signer: Signer {
            access_key: c.access_key_id.clone(),
            secret: secret.into(),
            region: signing_region(c).into(),
        },
        app: false,
    }
}

/// LocDev's server, for one site.
pub fn local(port: u16, access_key: &str, secret: &str) -> Client {
    Client {
        // An IP address: the SDKs then keep the bucket in the path by themselves.
        endpoint: format!("http://127.0.0.1:{port}"),
        signer: Signer {
            access_key: access_key.into(),
            secret: secret.into(),
            region: "us-east-1".into(),
        },
        app: true,
    }
}

/// What the site's processes get. The names are the ones the AWS SDKs read
/// by themselves, plus Laravel's.
pub fn env(
    connection: Option<&StorageConnection>,
    client: &Client,
    bucket: &str,
    laravel: bool,
) -> Vec<(String, String)> {
    let aws = connection.is_some_and(|c| c.provider == P::Aws);
    let path_style =
        connection.is_none_or(|c| matches!(c.provider, P::R2 | P::Supabase | P::Custom));
    let signer = &client.signer;
    let mut out = vec![
        ("AWS_ACCESS_KEY_ID", signer.access_key.clone()),
        ("AWS_SECRET_ACCESS_KEY", signer.secret.clone()),
        ("AWS_REGION", signer.region.clone()),
        ("AWS_DEFAULT_REGION", signer.region.clone()),
        ("AWS_BUCKET", bucket.to_string()),
        ("AWS_USE_PATH_STYLE_ENDPOINT", path_style.to_string()),
    ];
    if !aws {
        out.push(("AWS_ENDPOINT_URL_S3", client.endpoint.clone()));
        out.push(("AWS_ENDPOINT", client.endpoint.clone()));
        // Newer SDKs add checksums that other services may not know.
        for key in [
            "AWS_REQUEST_CHECKSUM_CALCULATION",
            "AWS_RESPONSE_CHECKSUM_VALIDATION",
        ] {
            out.push((key, "when_required".into()));
        }
    }
    if laravel {
        out.push(("FILESYSTEM_DISK", "s3".into()));
    }
    out.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

/// The same, to show: a real service's secret isn't in it.
pub fn shown(env: Vec<(String, String)>, real: bool) -> Vec<StorageVar> {
    env.into_iter()
        .map(|(key, value)| StorageVar {
            value: (!real || key != "AWS_SECRET_ACCESS_KEY").then_some(value),
            key,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn connection(provider: P) -> StorageConnection {
        StorageConnection {
            id: "mine".into(),
            provider,
            region: "eu-west-1".into(),
            account: "abc123".into(),
            endpoint: "https://s3.example.com/".into(),
            access_key_id: "KEY".into(),
        }
    }

    #[test]
    fn each_provider_has_its_address() {
        for (provider, expected) in [
            (P::Aws, "https://s3.eu-west-1.amazonaws.com"),
            (P::R2, "https://abc123.r2.cloudflarestorage.com"),
            (P::Spaces, "https://eu-west-1.digitaloceanspaces.com"),
            (P::B2, "https://s3.eu-west-1.backblazeb2.com"),
            (P::Wasabi, "https://s3.eu-west-1.wasabisys.com"),
            (P::Supabase, "https://abc123.supabase.co/storage/v1/s3"),
            (P::Custom, "https://s3.example.com"),
        ] {
            let c = check(connection(provider)).unwrap();
            assert_eq!(endpoint(&c), expected);
        }
        assert_eq!(check(connection(P::R2)).unwrap().region, "auto");
    }

    #[test]
    fn nothing_typed_can_change_the_host() {
        for change in [
            |c: &mut StorageConnection| c.region = "x.evil.com/".into(),
            |c: &mut StorageConnection| c.region = String::new(),
            |c: &mut StorageConnection| c.id = "My Bucket".into(),
            |c: &mut StorageConnection| c.access_key_id = "a b".into(),
        ] {
            let mut c = connection(P::Aws);
            change(&mut c);
            assert!(check(c).is_err());
        }
        let mut c = connection(P::Custom);
        c.endpoint = "https://user@evil.com".into();
        assert!(check(c.clone()).is_err());
        c.endpoint = "ftp://x".into();
        assert!(check(c).is_err());
    }

    #[test]
    fn the_secret_of_a_real_service_is_not_shown() {
        let c = connection(P::Aws);
        let env = env(Some(&c), &client(&c, "s3cret"), "photos", true);
        assert!(!env.iter().any(|(k, _)| k == "AWS_ENDPOINT_URL_S3"));
        let shown = shown(env, true);
        assert!(shown.iter().all(|v| v.value.as_deref() != Some("s3cret")));
        assert!(shown.iter().any(|v| v.key == "FILESYSTEM_DISK"));
    }
}
