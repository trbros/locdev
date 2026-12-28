pub mod actions;
pub mod config;
pub mod db;
pub mod deploy;
pub mod deps;
pub mod detect;
pub mod domain;
pub mod editor;
pub mod email;
pub mod env;
pub mod error;
pub mod forward;
pub mod frameworks;
pub mod git;
pub mod host;
pub mod lan;
pub mod mail;
pub mod metrics;
pub mod mobile;
pub mod model;
pub mod observe;
pub mod packages;
pub mod park;
pub mod paths;
pub mod phpini;
pub mod process;
pub mod project_file;
pub mod protocol;
pub mod readme;
pub mod remote;
pub mod scaffold;
pub mod semver;
pub mod services;
pub mod storage;
pub mod subdomains;
pub mod transport;
pub mod tunnel;
pub mod update;
pub mod webhooks;

pub use domain::{DomainError, project_domain, project_name, slugify};
pub use error::{AppError, ErrorCode};

/// Top-level domain used for every local site.
pub const TLD: &str = "test";

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
