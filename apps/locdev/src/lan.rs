//! `locdev lan …`: open a site on a phone or another device on the same
//! network.

use std::process::ExitCode;

use anyhow::bail;
use clap::Subcommand;
use locdev_core::paths::Paths;
use locdev_core::protocol::{Request, Response};

use crate::daemon_call;
use crate::output::Output;

#[derive(Subcommand)]
pub(crate) enum LanCommand {
    /// Open a site to devices on the same network; prints its address and a QR code.
    Start { site: Option<String> },
    /// Close a site to the network.
    Stop { site: Option<String> },
    /// Sites open to the network, their addresses and who opened them.
    #[command(visible_alias = "ls")]
    List,
}

pub async fn run(command: LanCommand, paths: &Paths, out: &Output) -> anyhow::Result<ExitCode> {
    let (request, only) = match command {
        LanCommand::Start { site } => {
            let site = crate::site::resolve(paths, site).await?.project.name;
            (Request::LanStart { site: site.clone() }, Some(site))
        }
        LanCommand::Stop { site } => {
            let site = crate::site::resolve(paths, site).await?.project.name;
            daemon_call(paths, Request::LanStop { site: site.clone() }).await?;
            out.message(&format!("{site} is no longer open to the network."));
            return Ok(ExitCode::SUCCESS);
        }
        LanCommand::List => (Request::LanList, None),
    };
    let Response::LanShares(mut status) = daemon_call(paths, request).await? else {
        bail!("unexpected response from daemon");
    };
    if let Some(site) = &only {
        status.shares.retain(|s| s.site == *site);
    }
    out.lan(&status, only.is_some());
    Ok(ExitCode::SUCCESS)
}
