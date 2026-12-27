//! Subdomain transport: `admin.shop.test/users` answered by the app's own
//! `/admin/users`, for frameworks that only route by path. The code goes into
//! the project (`locdev-subdomains` has it), so production works the same way.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// `subdomains/config.json`, read by every language's package.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransportConfig {
    /// The site's own domains in production (`shop.com`).
    #[serde(default)]
    pub domains: Vec<String>,
    /// Subdomain (`admin`, `*.eu`, `*`) to path (`/admin`, `/tenants/:subdomain`).
    #[serde(default)]
    pub routes: BTreeMap<String, String>,
    /// Paths that stay as they are on every subdomain.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ignore: Vec<String>,
    /// The subdomain's root keeps its slash (Django: `/admin/`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trailing_slash: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransportSupport {
    /// The framework routes by host itself: nothing to add.
    Native,
    /// LocDev adds the files and connects them.
    Automatic,
    /// The rules can be read, but choosing what to show is the app's code.
    Manual,
    /// Nothing in the project runs per request (static files).
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransportState {
    None,
    /// Some of it is there: rules without the code, or code nothing calls.
    Partial,
    Ready,
}

/// One file the transport would create or change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransportFile {
    /// Relative to the project, with `/`.
    pub path: String,
    /// The whole text it would have.
    pub content: String,
    /// What changes in a file that exists; `None` for a new one.
    #[serde(default)]
    pub diff: Option<String>,
    /// The package's own code, the same in every project.
    #[serde(default)]
    pub library: bool,
}

/// An edit LocDev leaves to the user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransportStep {
    pub text: String,
    /// The file to edit, when it is known.
    #[serde(default)]
    pub file: Option<String>,
    #[serde(default)]
    pub code: Option<String>,
}

/// What a site has, and what `apply` would do. Nothing is written to make it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransportPlan {
    pub framework: String,
    pub support: TransportSupport,
    pub state: TransportState,
    /// How the framework does it by itself, or why LocDev can't.
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub docs: Option<String>,
    /// The rules this plan is for: the ones asked for, else the project's.
    pub config: TransportConfig,
    /// Rules that fit folders the project already has.
    #[serde(default)]
    pub suggested: BTreeMap<String, String>,
    #[serde(default)]
    pub files: Vec<TransportFile>,
    #[serde(default)]
    pub steps: Vec<TransportStep>,
    #[serde(default)]
    pub warnings: Vec<String>,
    /// Of everything `apply` would write.
    pub hash: String,
}
