//! `locdev subdomain …` and `locdev route <host>`: which subdomains reach a
//! site, and how one hostname is resolved, routed and certified.

use std::io::IsTerminal;
use std::process::ExitCode;

use anyhow::bail;
use clap::Subcommand;
use locdev_core::paths::Paths;
use locdev_core::protocol::{Request, Response};
use locdev_core::subdomains::{SubdomainRule, SubdomainTarget, Subdomains};
use locdev_core::transport::{TransportPlan, TransportState, TransportSupport};

use crate::output::Output;
use crate::{daemon_call, site};

#[derive(Subcommand)]
pub(crate) enum SubdomainCommand {
    /// The site's subdomain rules and whether unlisted ones reach it.
    #[command(visible_alias = "ls")]
    List { site: Option<String> },
    /// Route a subdomain (`api`, `admin.eu`, `*.tenants`) somewhere specific.
    Add {
        /// The part before the site's domain; a leading `*` is one or more labels.
        pattern: String,
        site: Option<String>,
        /// Send it to another server on this machine.
        #[arg(long, conflicts_with = "process")]
        port: Option<u16>,
        /// Send it to one of the site's auxiliary processes (its port).
        #[arg(long)]
        process: Option<String>,
    },
    /// Remove a rule.
    #[command(visible_alias = "rm")]
    Remove {
        pattern: String,
        site: Option<String>,
    },
    /// Whether unlisted subdomains (`*.site.test`) reach the site.
    Wildcard {
        #[arg(value_parser = ["on", "off"])]
        state: String,
        site: Option<String>,
    },
    /// Make the app answer its subdomains with its own routes, here and in production.
    Setup {
        site: Option<String>,
        /// A subdomain and its path: `admin=/admin`, `*=/tenants/:subdomain`.
        #[arg(long = "route", value_name = "SUBDOMAIN=PATH")]
        routes: Vec<String>,
        /// Take a subdomain out of the rules.
        #[arg(long = "remove", value_name = "SUBDOMAIN")]
        removed: Vec<String>,
        /// The site's domain in production (`shop.com`).
        #[arg(long = "domain", value_name = "DOMAIN")]
        domains: Vec<String>,
        /// A path that stays as it is on every subdomain (`/webhooks`).
        #[arg(long = "ignore", value_name = "PATH")]
        ignored: Vec<String>,
        /// Only show what would change.
        #[arg(long)]
        dry_run: bool,
        /// Write without asking.
        #[arg(long, short)]
        yes: bool,
    },
    /// Whether the app answers its subdomains, and what is missing.
    Check { site: Option<String> },
}

async fn save(
    paths: &Paths,
    name: String,
    subdomains: Subdomains,
    out: &Output,
) -> anyhow::Result<()> {
    let Response::Project { project } =
        daemon_call(paths, Request::SetSubdomains { name, subdomains }).await?
    else {
        bail!("unexpected response from daemon");
    };
    out.subdomains(&project);
    Ok(())
}

async fn transport(paths: &Paths, request: Request) -> anyhow::Result<TransportPlan> {
    let Response::SubdomainTransport(plan) = daemon_call(paths, request).await? else {
        bail!("unexpected response from daemon");
    };
    Ok(plan)
}

pub async fn run(
    command: SubdomainCommand,
    paths: &Paths,
    out: &Output,
) -> anyhow::Result<ExitCode> {
    match command {
        SubdomainCommand::List { site } => {
            let view = site::resolve(paths, site).await?;
            out.subdomains(&view);
        }
        SubdomainCommand::Add {
            pattern,
            site,
            port,
            process,
        } => {
            let view = site::resolve(paths, site).await?;
            let target = match (port, process) {
                (Some(port), _) => SubdomainTarget::Port { port },
                (None, Some(id)) => SubdomainTarget::Process { id },
                (None, None) => SubdomainTarget::Site,
            };
            let mut subdomains = view.project.subdomains.clone();
            let normalized =
                locdev_core::subdomains::normalize(&pattern).map_err(anyhow::Error::msg)?;
            subdomains.rules.retain(|r| r.pattern != normalized);
            subdomains.rules.push(SubdomainRule {
                pattern: normalized,
                target,
            });
            save(paths, view.project.name, subdomains, out).await?;
        }
        SubdomainCommand::Remove { pattern, site } => {
            let view = site::resolve(paths, site).await?;
            let normalized =
                locdev_core::subdomains::normalize(&pattern).map_err(anyhow::Error::msg)?;
            let mut subdomains = view.project.subdomains.clone();
            let before = subdomains.rules.len();
            subdomains.rules.retain(|r| r.pattern != normalized);
            if subdomains.rules.len() == before {
                bail!("{} has no rule for {normalized}", view.project.name);
            }
            save(paths, view.project.name, subdomains, out).await?;
        }
        SubdomainCommand::Wildcard { state, site } => {
            let view = site::resolve(paths, site).await?;
            let mut subdomains = view.project.subdomains.clone();
            subdomains.wildcard = state == "on";
            save(paths, view.project.name, subdomains, out).await?;
        }
        SubdomainCommand::Check { site } => {
            let view = site::resolve(paths, site).await?;
            let request = Request::SubdomainTransport {
                name: view.project.name.clone(),
                config: None,
            };
            let plan = transport(paths, request).await?;
            out.transport(&view.project.domain, &plan, false);
            let ok =
                plan.support == TransportSupport::Native || plan.state == TransportState::Ready;
            return Ok(if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            });
        }
        SubdomainCommand::Setup {
            site,
            routes,
            removed,
            domains,
            ignored,
            dry_run,
            yes,
        } => {
            let view = site::resolve(paths, site).await?;
            let name = view.project.name.clone();
            let request = |config| Request::SubdomainTransport {
                name: name.clone(),
                config,
            };
            let current = transport(paths, request(None)).await?;
            let mut config = current.config.clone();
            for route in &routes {
                let Some((pattern, path)) = route.split_once('=') else {
                    bail!("`{route}` isn't a rule: use `admin=/admin`");
                };
                config
                    .routes
                    .insert(pattern.trim().to_ascii_lowercase(), path.into());
            }
            for pattern in &removed {
                if config
                    .routes
                    .remove(&pattern.to_ascii_lowercase())
                    .is_none()
                {
                    bail!("the project has no rule for `{pattern}`");
                }
            }
            config.domains.extend(domains);
            config.ignore.extend(ignored);
            if config.routes.is_empty() {
                out.transport(&view.project.domain, &current, true);
                return Ok(ExitCode::SUCCESS);
            }
            let plan = transport(paths, request(Some(config.clone()))).await?;
            // One JSON document: the plan, or what was written.
            if !out.is_json() || dry_run || plan.files.is_empty() {
                out.transport(&view.project.domain, &plan, true);
            }
            if dry_run || plan.files.is_empty() {
                return Ok(ExitCode::SUCCESS);
            }
            if !yes {
                if !std::io::stdin().is_terminal() {
                    bail!("run it on a terminal to confirm, or pass --yes");
                }
                eprint!("Write {} file(s)? [y/N] ", plan.files.len());
                let mut answer = String::new();
                std::io::stdin().read_line(&mut answer)?;
                if !matches!(answer.trim(), "y" | "Y" | "yes") {
                    eprintln!("Nothing written.");
                    return Ok(ExitCode::SUCCESS);
                }
            }
            let apply = Request::SubdomainTransportApply {
                name: name.clone(),
                config,
                hash: plan.hash,
            };
            let done = transport(paths, apply).await?;
            out.transport_written(&view.project.domain, &done);
        }
    }
    Ok(ExitCode::SUCCESS)
}

pub async fn route(paths: &Paths, host: String, out: &Output) -> anyhow::Result<ExitCode> {
    let Response::HostExplain(explain) = daemon_call(paths, Request::ExplainHost { host }).await?
    else {
        bail!("unexpected response from daemon");
    };
    out.host_explain(&explain);
    let ok = explain.route.problem.is_none()
        && explain
            .dns
            .answers
            .iter()
            .any(|a| a == "127.0.0.1" || a == "::1");
    Ok(if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
