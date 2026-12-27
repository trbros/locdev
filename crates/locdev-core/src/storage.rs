//! File storage: LocDev's own S3-compatible server for development, the real
//! services a site can use instead, and the files a bucket has. The app under
//! development talks to either one with the official SDK; only its
//! environment changes.

use serde::{Deserialize, Serialize};

use crate::transport::{TransportFile, TransportStep};

/// Services with an S3-compatible API that takes signed URLs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StorageProvider {
    Aws,
    R2,
    Spaces,
    B2,
    Wasabi,
    Supabase,
    /// Any other one, by its endpoint (MinIO, RustFS, Garage…).
    Custom,
}

impl StorageProvider {
    pub const ALL: [Self; 7] = [
        Self::Aws,
        Self::R2,
        Self::Spaces,
        Self::B2,
        Self::Wasabi,
        Self::Supabase,
        Self::Custom,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Aws => "aws",
            Self::R2 => "r2",
            Self::Spaces => "spaces",
            Self::B2 => "b2",
            Self::Wasabi => "wasabi",
            Self::Supabase => "supabase",
            Self::Custom => "custom",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Aws => "Amazon S3",
            Self::R2 => "Cloudflare R2",
            Self::Spaces => "DigitalOcean Spaces",
            Self::B2 => "Backblaze B2",
            Self::Wasabi => "Wasabi",
            Self::Supabase => "Supabase Storage",
            Self::Custom => "S3-compatible",
        }
    }
}

impl std::str::FromStr for StorageProvider {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        Self::ALL.into_iter().find(|p| p.id() == s).ok_or_else(|| {
            format!("unknown provider `{s}` (aws, r2, spaces, b2, wasabi, supabase, custom)")
        })
    }
}

/// An account at a real service. The secret key is in the vault, never here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageConnection {
    /// Letters, digits and dashes; what a site refers to.
    pub id: String,
    pub provider: StorageProvider,
    /// `us-east-1`; `auto` for R2.
    #[serde(default)]
    pub region: String,
    /// R2: the account id. Supabase: the project reference.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub account: String,
    /// Only for `Custom`; the other ones have theirs by region or account.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub endpoint: String,
    pub access_key_id: String,
}

/// Where a site's files go.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageSettings {
    /// A connection's id; `None` is LocDev's own server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connection: Option<String>,
    pub bucket: String,
}

/// An environment variable the site gets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageVar {
    pub key: String,
    /// `None` for a real service's secret.
    #[serde(default)]
    pub value: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageSite {
    pub name: String,
    /// `None`: LocDev does nothing about the site's files.
    #[serde(default)]
    pub settings: Option<StorageSettings>,
    /// The bucket to offer for it.
    pub default_bucket: String,
    #[serde(default)]
    pub env: Vec<StorageVar>,
    /// Variables of the project's `.env` that LocDev's replace meanwhile.
    #[serde(default)]
    pub replaces: Vec<String>,
    /// Why the site gets nothing in spite of its settings.
    #[serde(default)]
    pub error: Option<String>,
    /// The site is running with other settings.
    #[serde(default)]
    pub restart_needed: bool,
}

/// What a provider asks for, with its own documentation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageProviderInfo {
    pub provider: StorageProvider,
    pub label: String,
    /// Where to create the keys and what to pick there.
    pub help: String,
    pub docs: String,
    pub needs_region: bool,
    pub needs_account: bool,
    pub needs_endpoint: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct StorageStatus {
    /// Port of LocDev's server on 127.0.0.1.
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub error: Option<String>,
    pub connections: Vec<StorageConnection>,
    pub providers: Vec<StorageProviderInfo>,
    pub sites: Vec<StorageSite>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredFile {
    pub key: String,
    pub size: u64,
    /// Unix milliseconds.
    pub modified: u64,
    /// Known without another request only on LocDev's server.
    #[serde(default)]
    pub content_type: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct StoragePage {
    pub folders: Vec<String>,
    pub files: Vec<StoredFile>,
    /// Pass it back for the next page.
    #[serde(default)]
    pub next: Option<String>,
}

/// One request LocDev's server answered, for debugging uploads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageRequest {
    pub at: u64,
    pub method: String,
    pub bucket: String,
    pub key: String,
    pub status: u16,
    /// The URL carried the signature.
    pub signed_url: bool,
    /// S3's error code and what LocDev can say about it.
    #[serde(default)]
    pub error: Option<String>,
}

/// What `setup` would add to a project. Nothing is written to make it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoragePlan {
    pub framework: String,
    /// What the project gets, or why LocDev has no code for it.
    pub note: String,
    pub docs: String,
    #[serde(default)]
    pub files: Vec<TransportFile>,
    #[serde(default)]
    pub steps: Vec<TransportStep>,
    /// Official packages that aren't installed yet.
    #[serde(default)]
    pub packages: Vec<String>,
    /// The registry they come from (`packages::Registry` id).
    #[serde(default)]
    pub registry: Option<crate::packages::Registry>,
    pub hash: String,
}

/// The bucket a site gets when nobody names one: its own name, made to fit.
pub fn default_bucket(site: &str) -> String {
    let name: String = site.chars().take(56).collect();
    let name = name.trim_end_matches('-');
    match name.len() {
        0..=2 => format!("{name}-files"),
        _ => name.into(),
    }
}

/// S3's rules for a bucket's name, which every provider accepts.
pub fn check_bucket(name: &str) -> Result<(), String> {
    let ok = (3..=63).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.')
        && name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name.ends_with(|c: char| c.is_ascii_alphanumeric())
        && !name.contains("..");
    ok.then_some(()).ok_or_else(|| {
        format!("`{name}` isn't a bucket name: 3 to 63 lowercase letters, digits, dots and dashes")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_site_has_a_bucket_name() {
        let long = "a-".repeat(60);
        for site in ["x", "ab", "shop", "my-shop-2", &long] {
            check_bucket(&default_bucket(site)).unwrap();
        }
        assert_eq!(default_bucket("shop"), "shop");
        for bad in ["ab", "Shop", "a..b", "-shop", "shop/"] {
            assert!(check_bucket(bad).is_err(), "{bad}");
        }
    }
}
