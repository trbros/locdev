//! `locdev.toml`: what a project needs to run, kept with its code, so a
//! teammate goes from `git clone` to a running site with `locdev setup`.
//!
//! The file comes from whoever wrote the repository, so reading it never
//! runs anything: its commands are shown and run only when the user asks.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::model::RuntimeKind;
use crate::services::ServiceKind;

pub const NAME: &str = "locdev.toml";

const HEADER: &str = "# How this project runs with LocDev (https://locdev.app): `locdev setup`.\n";

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectFile {
    /// The site's name: `shop` answers at https://shop.test.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The dev server; `{port}` is replaced with the site's port.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub node: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub php: Option<String>,
    /// HTTPS only.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub secure: bool,
    /// Copied to `.env` when there is none: usually `.env.example`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env: Option<String>,
    /// Commands that prepare a fresh clone, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub setup: Vec<String>,
    /// `pnpm = "9"`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tools: BTreeMap<RuntimeKind, String>,
    /// `postgres = "17"`; `"*"` takes any version.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub services: BTreeMap<ServiceKind, String>,
    /// More processes of the site: `queue = "php artisan queue:work"`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub processes: BTreeMap<String, String>,
}

impl ProjectFile {
    pub fn parse(text: &str) -> Result<Self, String> {
        let file: Self = toml::from_str(text).map_err(|e| format!("{NAME}: {}", e.message()))?;
        if let Some(name) = &file.env
            && !(name.starts_with(".env") && !name.contains(['/', '\\']))
        {
            return Err(format!(
                "{NAME}: `env` is a .env file next to it, like \".env.example\""
            ));
        }
        for id in file.processes.keys() {
            let ok = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
            if id.is_empty() || !id.chars().all(ok) {
                return Err(format!(
                    "{NAME}: `{id}` isn't a process id (lowercase letters, digits and -)"
                ));
            }
        }
        Ok(file)
    }

    /// The folder's file; `None` when it has none.
    pub fn read(root: &Path) -> Result<Option<Self>, String> {
        match std::fs::read_to_string(root.join(NAME)) {
            Ok(text) => Self::parse(&text).map(Some),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("{NAME}: {e}")),
        }
    }

    pub fn write(&self) -> String {
        format!(
            "{HEADER}{}",
            toml::to_string_pretty(self).unwrap_or_default()
        )
    }
}

/// A service the file asks for, and what this computer has of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WantedService {
    pub kind: ServiceKind,
    pub version: String,
    pub state: WantedState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WantedState {
    Running,
    /// LocDev has an instance, stopped: setup starts it.
    Stopped,
    /// Installed, with no instance: setup creates one.
    Installed,
    /// The user has to install it first.
    Missing,
}

/// The file of a site, with what `locdev setup` would do.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ProjectFileView {
    #[serde(default)]
    pub file: Option<ProjectFile>,
    /// Why it couldn't be read.
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub services: Vec<WantedService>,
    /// `.env` is missing and would be copied from `file.env`.
    #[serde(default)]
    pub creates_env: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_survives_the_round_trip() {
        let text = r#"
name = "shop"
command = "npm run dev -- --port {port}"
node = "24"
env = ".env.example"
setup = ["npm install", "npm run migrate"]
[tools]
pnpm = "9"
[services]
postgres = "17"
[processes]
queue = "npm run queue"
"#;
        let file = ProjectFile::parse(text).unwrap();
        assert_eq!(file.services[&ServiceKind::Postgres], "17");
        assert_eq!(ProjectFile::parse(&file.write()).unwrap(), file);
    }

    #[test]
    fn mistakes_are_named_and_env_stays_in_the_folder() {
        assert!(
            ProjectFile::parse("comand = \"x\"")
                .unwrap_err()
                .contains("comand")
        );
        assert!(ProjectFile::parse("env = \"../../.ssh/id\"").is_err());
        assert!(ProjectFile::parse("env = \".env/../../x\"").is_err());
        assert!(ProjectFile::parse("[processes]\n\"a b\" = \"x\"").is_err());
    }
}
