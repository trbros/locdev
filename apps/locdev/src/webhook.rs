//! `locdev webhook …`: what each site received, sending it again, and
//! sample events of the usual services.

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, bail};
use clap::Subcommand;
use locdev_core::paths::Paths;
use locdev_core::protocol::{Request, Response};
use locdev_core::webhooks::{WebhookDetail, WebhookProvider, WebhookSite, WebhookStatus};

use crate::output::Output;
use crate::work::confirm;
use crate::{daemon_call, site};

#[derive(Subcommand)]
pub(crate) enum WebhookCommand {
    /// What the site received, newest first.
    #[command(visible_alias = "ls")]
    List { site: Option<String> },
    /// One webhook: headers, body, signature and what the site answered.
    Show {
        /// From `locdev webhook list` (default: the newest).
        id: Option<String>,
        #[arg(long)]
        site: Option<String>,
    },
    /// Send a webhook to the site again, with a new signature.
    Replay {
        /// From `locdev webhook list` (default: the newest).
        id: Option<String>,
        #[arg(long)]
        site: Option<String>,
        /// Another path of the site.
        #[arg(long)]
        path: Option<String>,
        /// A file with another body.
        #[arg(long)]
        body: Option<PathBuf>,
        /// Keep the signature it came with.
        #[arg(long)]
        original: bool,
    },
    /// Send a sample event, signed with the site's own secret.
    Send {
        /// stripe, github, mercado-pago, shopify, paddle, slack, standard or other.
        provider: WebhookProvider,
        /// `checkout.session.completed` (default: the service's first sample).
        event: Option<String>,
        #[arg(long)]
        site: Option<String>,
        /// Default: the last one this service used.
        #[arg(long)]
        path: Option<String>,
        /// A file with the body.
        #[arg(long)]
        body: Option<PathBuf>,
    },
    /// The events `send` knows.
    Samples,
    /// Paths kept even when LocDev doesn't know who sent the request.
    Paths {
        /// `/hooks/pix`; none: show them.
        paths: Vec<String>,
        #[arg(long)]
        site: Option<String>,
        /// Take these out instead.
        #[arg(long)]
        remove: bool,
    },
    /// Which variable has a service's signing secret, when it isn't a usual name.
    Secret {
        provider: WebhookProvider,
        /// The variable's name, never the secret itself; none: back to the usual names.
        variable: Option<String>,
        #[arg(long)]
        site: Option<String>,
    },
    /// Forget what the site received.
    Clear {
        site: Option<String>,
        /// Don't ask for confirmation.
        #[arg(short, long)]
        yes: bool,
    },
}

async fn status(paths: &Paths, request: Request) -> anyhow::Result<WebhookStatus> {
    match daemon_call(paths, request).await? {
        Response::WebhookStatus(status) => Ok(status),
        other => bail!("unexpected response from daemon: {other:?}"),
    }
}

async fn webhook(paths: &Paths, request: Request) -> anyhow::Result<WebhookDetail> {
    match daemon_call(paths, request).await? {
        Response::Webhook(webhook) => Ok(webhook),
        other => bail!("unexpected response from daemon: {other:?}"),
    }
}

fn of(status: WebhookStatus, name: &str) -> anyhow::Result<WebhookSite> {
    let site = status.sites.into_iter().find(|s| s.name == name);
    site.with_context(|| format!("{name} has no port, so it receives nothing"))
}

fn read(file: Option<PathBuf>) -> anyhow::Result<Option<String>> {
    file.map(|f| std::fs::read_to_string(&f).with_context(|| f.display().to_string()))
        .transpose()
}

/// A failed delivery fails the command, for scripts.
fn outcome(webhook: &WebhookDetail) -> ExitCode {
    match webhook.summary.status {
        Some(status) if status < 400 => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}

pub async fn run(command: WebhookCommand, paths: &Paths, out: &Output) -> anyhow::Result<ExitCode> {
    let name = async |site| -> anyhow::Result<String> {
        Ok(site::resolve(paths, site).await?.project.name)
    };
    let list =
        async |site: &str| match daemon_call(paths, Request::WebhookList { site: site.into() })
            .await?
        {
            Response::Webhooks { webhooks } => Ok(webhooks),
            other => bail!("unexpected response from daemon: {other:?}"),
        };
    let newest = async |site: &str, id: Option<String>| match id {
        Some(id) => Ok(id),
        None => list(site)
            .await?
            .into_iter()
            .next()
            .map(|w| w.id)
            .with_context(|| format!("{site} received no webhook yet")),
    };
    match command {
        WebhookCommand::List { site } => out.webhooks(&list(&name(site).await?).await?),
        WebhookCommand::Show { id, site } => {
            let site = name(site).await?;
            let id = newest(&site, id).await?;
            out.webhook(&webhook(paths, Request::WebhookGet { site, id }).await?);
        }
        WebhookCommand::Replay {
            id,
            site,
            path,
            body,
            original,
        } => {
            let site = name(site).await?;
            let request = Request::WebhookReplay {
                id: newest(&site, id).await?,
                site,
                path,
                body: read(body)?,
                original,
            };
            let webhook = webhook(paths, request).await?;
            out.webhook_answer(&webhook);
            return Ok(outcome(&webhook));
        }
        WebhookCommand::Send {
            provider,
            event,
            site,
            path,
            body,
        } => {
            let site = name(site).await?;
            let status = status(paths, Request::WebhookStatus).await?;
            let sample = status
                .samples
                .iter()
                .filter(|s| s.provider == provider)
                .find(|s| event.as_ref().is_none_or(|e| *e == s.event))
                .cloned();
            let body = match read(body)? {
                Some(body) => body,
                None => sample
                    .as_ref()
                    .map(|s| s.body.clone())
                    .context("LocDev has no sample of this event: give its body with --body (`locdev webhook samples` lists the ones it has)")?,
            };
            let event = event.or(sample.map(|s| s.event)).unwrap_or_default();
            let path = match path {
                Some(path) => path,
                None => of(status, &site)?
                    .paths
                    .remove(&provider)
                    .context("where to? Give your webhook's path with --path /webhook")?,
            };
            let request = Request::WebhookSend {
                site,
                provider,
                event,
                path,
                body,
            };
            let webhook = webhook(paths, request).await?;
            out.webhook_answer(&webhook);
            return Ok(outcome(&webhook));
        }
        WebhookCommand::Samples => {
            out.webhook_samples(&status(paths, Request::WebhookStatus).await?.samples);
        }
        WebhookCommand::Paths {
            paths: given,
            site,
            remove,
        } => {
            let name = name(site).await?;
            let mut site = of(status(paths, Request::WebhookStatus).await?, &name)?;
            if !given.is_empty() {
                let mut settings = site.settings;
                if remove {
                    settings.paths.retain(|p| !given.contains(p));
                } else {
                    settings.paths.extend(given);
                }
                let request = Request::WebhookSettings {
                    site: name.clone(),
                    settings,
                };
                site = of(status(paths, request).await?, &name)?;
            }
            out.webhook_site(&site);
        }
        WebhookCommand::Secret {
            provider,
            variable,
            site,
        } => {
            let name = name(site).await?;
            let site = of(status(paths, Request::WebhookStatus).await?, &name)?;
            let mut settings = site.settings;
            match variable {
                Some(variable) => settings.secrets.insert(provider, variable),
                None => settings.secrets.remove(&provider),
            };
            let request = Request::WebhookSettings {
                site: name.clone(),
                settings,
            };
            out.webhook_site(&of(status(paths, request).await?, &name)?);
        }
        WebhookCommand::Clear { site, yes } => {
            let site = name(site).await?;
            if !yes {
                confirm(&format!("Forget every webhook {site} received?"))?;
            }
            let request = Request::WebhookClear {
                site: site.clone(),
                id: None,
            };
            daemon_call(paths, request).await?;
            out.note(&format!("Forgot {site}'s webhooks."));
        }
    }
    Ok(ExitCode::SUCCESS)
}
