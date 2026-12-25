//! A site's README, shown on its overview.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Readme {
    /// Relative to the site's folder (`README.md`, `docs/README.md`).
    pub file: String,
    /// Written in Markdown (else shown as plain text).
    pub markdown: bool,
    pub text: String,
    /// Longer than what is sent.
    #[serde(default)]
    pub truncated: bool,
}
