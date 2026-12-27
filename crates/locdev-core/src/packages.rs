//! Finding and installing new packages, from each language's official
//! registry only.

use serde::{Deserialize, Serialize};

use crate::deps::Advisory;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Registry {
    Npm,
    Packagist,
    Pypi,
    Rubygems,
    Crates,
    Nuget,
    Go,
}

impl Registry {
    pub const ALL: [Self; 7] = [
        Self::Npm,
        Self::Packagist,
        Self::Pypi,
        Self::Rubygems,
        Self::Crates,
        Self::Nuget,
        Self::Go,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Npm => "npm",
            Self::Packagist => "packagist",
            Self::Pypi => "pypi",
            Self::Rubygems => "rubygems",
            Self::Crates => "crates",
            Self::Nuget => "nuget",
            Self::Go => "go",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Npm => "npm",
            Self::Packagist => "Packagist",
            Self::Pypi => "PyPI",
            Self::Rubygems => "RubyGems",
            Self::Crates => "crates.io",
            Self::Nuget => "NuGet",
            Self::Go => "Go modules",
        }
    }

    /// PyPI and Go have no search API: only an exact name is found.
    pub fn searchable(self) -> bool {
        !matches!(self, Self::Pypi | Self::Go)
    }
}

impl std::str::FromStr for Registry {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        Self::ALL.into_iter().find(|r| r.id() == s).ok_or_else(|| {
            format!("unknown registry `{s}` (npm, packagist, pypi, rubygems, crates, nuget, go)")
        })
    }
}

/// One search result.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageHit {
    pub name: String,
    /// Empty when the search doesn't say.
    #[serde(default)]
    pub version: String,
    pub description: String,
    #[serde(default)]
    pub downloads: Option<Downloads>,
    #[serde(default)]
    pub repository: Option<String>,
    /// Its page in the registry.
    pub page: String,
    /// The project already declares it.
    #[serde(default)]
    pub installed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Downloads {
    pub count: u64,
    pub period: Period,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Period {
    Week,
    Month,
    /// The last 90 days (crates.io).
    Quarter,
    Total,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageSearch {
    pub registry: Registry,
    /// The registries the project's files ask for.
    pub registries: Vec<Registry>,
    pub hits: Vec<PackageHit>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignalLevel {
    /// Evidence the registry itself publishes.
    Good,
    Info,
    Warning,
    /// LocDev doesn't install it.
    Blocked,
}

/// One fact about where a package comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Signal {
    pub level: SignalLevel,
    pub text: String,
}

/// A package at the version that would be installed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageCheck {
    pub name: String,
    pub version: String,
    /// The user asked for this version (`PackageSpec::exact`).
    #[serde(default)]
    pub exact: bool,
    pub description: String,
    #[serde(default)]
    pub repository: Option<String>,
    pub page: String,
    #[serde(default)]
    pub license: Option<String>,
    pub signals: Vec<Signal>,
    #[serde(default)]
    pub advisories: Vec<Advisory>,
}

/// A name, and a version when it isn't the newest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageSpec {
    pub name: String,
    #[serde(default)]
    pub version: Option<String>,
    /// Keep the project on this version: no range that lets a newer one in.
    /// A plan always sets it when it was asked for a version.
    #[serde(default)]
    pub exact: bool,
}

/// What installing would run, shown before anything does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallPlan {
    pub project: String,
    pub registry: Registry,
    pub packages: Vec<PackageCheck>,
    pub commands: Vec<Vec<String>>,
    pub files: Vec<String>,
    pub dev: bool,
    pub run_scripts: bool,
    pub warnings: Vec<String>,
}
