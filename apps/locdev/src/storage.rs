//! `locdev storage …`: where each site's uploads go, the files that are
//! there, and the upload code for the site's framework.

use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, bail};
use clap::Subcommand;
use locdev_core::packages::PackageSpec;
use locdev_core::paths::Paths;
use locdev_core::protocol::{Request, Response};
use locdev_core::storage::{
    StorageConnection, StoragePlan, StorageProvider, StorageSettings, StorageStatus, default_bucket,
};

use crate::output::Output;
use crate::work::{add, confirm};
use crate::{daemon_call, site};

#[derive(Subcommand)]
pub(crate) enum StorageCommand {
    /// The local storage, your accounts and what each site gets.
    Status,
    /// Save an account of a real service; the secret key is read from stdin into the vault.
    Connect {
        /// A name for it: `r2`, `client-aws`…
        id: String,
        /// aws, r2, spaces, b2, wasabi, supabase or custom.
        #[arg(long)]
        provider: StorageProvider,
        /// The access key ID (not the secret).
        #[arg(long)]
        key_id: String,
        /// The bucket's region (`us-east-1`); not needed for R2.
        #[arg(long, default_value = "")]
        region: String,
        /// Cloudflare's account ID, or Supabase's project reference.
        #[arg(long, default_value = "")]
        account: String,
        /// The address of another S3-compatible service.
        #[arg(long, default_value = "")]
        endpoint: String,
    },
    /// Forget an account and its secret key.
    Disconnect { id: String },
    /// Check that an account opens a bucket.
    Test {
        id: String,
        #[arg(long)]
        bucket: String,
    },
    /// Choose where a site's uploads go: `local`, `off` or an account's name.
    Use {
        target: String,
        site: Option<String>,
        /// Default: the site's name.
        #[arg(long)]
        bucket: Option<String>,
    },
    /// The files in the site's bucket.
    #[command(visible_alias = "ls")]
    Files {
        site: Option<String>,
        /// A folder (`uploads/`).
        #[arg(long, default_value = "")]
        prefix: String,
        /// The next page, as the last one printed it.
        #[arg(long)]
        next: Option<String>,
    },
    /// Send a file of this computer to the site's bucket.
    Put {
        file: PathBuf,
        site: Option<String>,
        /// Its name in the bucket (default: the file's).
        #[arg(long = "as")]
        key: Option<String>,
    },
    /// Delete files from the site's bucket.
    #[command(visible_alias = "rm")]
    Remove {
        #[arg(required = true)]
        keys: Vec<String>,
        #[arg(long)]
        site: Option<String>,
        /// Don't ask for confirmation.
        #[arg(short, long)]
        yes: bool,
    },
    /// A signed link to a file, the kind your site makes.
    Link {
        key: String,
        #[arg(long)]
        site: Option<String>,
        /// How long it works (up to 7 days: 10080).
        #[arg(long, default_value_t = 60)]
        minutes: u64,
        /// The browser downloads it instead of showing it.
        #[arg(long)]
        download: bool,
    },
    /// What the local storage answered to the site, with why it refused.
    Requests { site: Option<String> },
    /// Add upload code for the site's framework and its official SDK, after showing both.
    Setup {
        site: Option<String>,
        /// Only show what would change.
        #[arg(long)]
        dry_run: bool,
        /// Don't install the packages.
        #[arg(long)]
        no_install: bool,
        /// Write and install without asking.
        #[arg(short, long)]
        yes: bool,
    },
}

async fn status(paths: &Paths, request: Request) -> anyhow::Result<StorageStatus> {
    match daemon_call(paths, request).await? {
        Response::StorageStatus(status) => Ok(status),
        other => bail!("unexpected response from daemon: {other:?}"),
    }
}

async fn setup(paths: &Paths, request: Request) -> anyhow::Result<StoragePlan> {
    match daemon_call(paths, request).await? {
        Response::StorageSetup(plan) => Ok(plan),
        other => bail!("unexpected response from daemon: {other:?}"),
    }
}

pub async fn run(command: StorageCommand, paths: &Paths, out: &Output) -> anyhow::Result<ExitCode> {
    let name = async |site| -> anyhow::Result<String> {
        Ok(site::resolve(paths, site).await?.project.name)
    };
    match command {
        StorageCommand::Status => out.storage_status(&status(paths, Request::StorageStatus).await?),
        StorageCommand::Connect {
            id,
            provider,
            key_id,
            region,
            account,
            endpoint,
        } => {
            if std::io::stdin().is_terminal() {
                eprint!("Secret access key (kept in the LocDev vault): ");
            }
            // From stdin, never from an argument (which shell history keeps).
            let secret = crate::vcs::read_secret()?;
            let request = Request::StorageConnect {
                connection: StorageConnection {
                    id: id.clone(),
                    provider,
                    region,
                    account,
                    endpoint,
                    access_key_id: key_id,
                },
                secret: Some(secret),
            };
            status(paths, request).await?;
            out.note(&format!(
                "Saved. `locdev storage test {id} --bucket <name>` checks it."
            ));
        }
        StorageCommand::Disconnect { id } => {
            status(paths, Request::StorageDisconnect { id: id.clone() }).await?;
            out.note(&format!("Forgot {id} and its secret key."));
        }
        StorageCommand::Test { id, bucket } => {
            let request = Request::StorageTest {
                id: id.clone(),
                bucket: bucket.clone(),
            };
            daemon_call(paths, request).await?;
            out.note(&format!("{id} opens the bucket {bucket}."));
        }
        StorageCommand::Use {
            target,
            site,
            bucket,
        } => {
            let name = name(site).await?;
            let connection = Some(target.clone()).filter(|t| t != "local");
            let settings = (target != "off").then(|| StorageSettings {
                connection,
                bucket: bucket.unwrap_or_else(|| default_bucket(&name)),
            });
            let request = Request::StorageUse {
                name: name.clone(),
                settings,
            };
            let status = status(paths, request).await?;
            let site = status.sites.iter().find(|s| s.name == name);
            out.storage_site(site.context("the site is gone")?);
        }
        StorageCommand::Files { site, prefix, next } => {
            let request = Request::StorageFiles {
                name: name(site).await?,
                prefix,
                next,
            };
            let Response::StorageFiles(page) = daemon_call(paths, request).await? else {
                bail!("unexpected response from daemon");
            };
            out.storage_files(&page);
        }
        StorageCommand::Put { file, site, key } => {
            let path = std::path::absolute(&file)?;
            let key = match key {
                Some(key) => key,
                None => path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .context("the file has no name; use --as")?
                    .to_string(),
            };
            let request = Request::StorageUpload {
                name: name(site).await?,
                key: key.clone(),
                path,
            };
            daemon_call(paths, request).await?;
            out.note(&format!("Sent {key}."));
        }
        StorageCommand::Remove { keys, site, yes } => {
            let name = name(site).await?;
            if !yes {
                let status = status(paths, Request::StorageStatus).await?;
                let settings = status
                    .sites
                    .into_iter()
                    .find(|s| s.name == name)
                    .and_then(|s| s.settings);
                let at = settings
                    .and_then(|s| s.connection)
                    .unwrap_or_else(|| "the local storage".into());
                confirm(&format!("Delete {} from {at}?", keys.join(", ")))?;
            }
            let count = keys.len();
            daemon_call(paths, Request::StorageDelete { name, keys }).await?;
            out.note(&format!("Deleted {count} file(s)."));
        }
        StorageCommand::Link {
            key,
            site,
            minutes,
            download,
        } => {
            let request = Request::StorageLink {
                name: name(site).await?,
                key,
                expires: minutes.saturating_mul(60),
                download,
            };
            let Response::StorageLink { url } = daemon_call(paths, request).await? else {
                bail!("unexpected response from daemon");
            };
            out.storage_link(&url);
        }
        StorageCommand::Requests { site } => {
            let request = Request::StorageRequests {
                name: name(site).await?,
            };
            let Response::StorageRequests { requests } = daemon_call(paths, request).await? else {
                bail!("unexpected response from daemon");
            };
            out.storage_requests(&requests);
        }
        StorageCommand::Setup {
            site,
            dry_run,
            no_install,
            yes,
        } => {
            let name = name(site).await?;
            let plan = setup(paths, Request::StorageSetup { name: name.clone() }).await?;
            out.storage_plan(&plan);
            if dry_run {
                return Ok(ExitCode::SUCCESS);
            }
            if !plan.files.is_empty() {
                if !yes {
                    confirm(&format!("Write {} file(s)?", plan.files.len()))?;
                }
                let request = Request::StorageSetupApply {
                    name: name.clone(),
                    hash: plan.hash,
                };
                setup(paths, request).await?;
                if !out.is_json() {
                    out.note("Written.");
                }
            }
            if let (Some(registry), false, false) =
                (plan.registry, plan.packages.is_empty(), no_install)
            {
                let packages = plan
                    .packages
                    .into_iter()
                    .map(|name| PackageSpec {
                        name,
                        version: None,
                        exact: false,
                    })
                    .collect();
                return add(paths, out, &name, registry, packages, false, false, yes).await;
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}
