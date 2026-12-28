//! `locdev mobile …`: LocDev's app on the phone, paired by a code.

use std::process::ExitCode;

use anyhow::bail;
use clap::Subcommand;
use locdev_core::mobile::MobileStatus;
use locdev_core::paths::Paths;
use locdev_core::protocol::{Request, Response};

use crate::daemon_call;
use crate::output::Output;

#[derive(Subcommand)]
pub(crate) enum MobileCommand {
    /// Pair a phone: shows a QR code for the LocDev app, good for one device and five minutes.
    Pair {
        /// Let it edit files, run commands and update packages too; otherwise it sees, starts and stops.
        #[arg(long)]
        full: bool,
    },
    /// Paired phones, their access and which are connected.
    #[command(visible_alias = "ls")]
    List,
    /// Change what a paired phone may do.
    Access {
        /// Its name or id, from `locdev mobile list`.
        device: String,
        /// `full` edits and runs commands; `watch` sees, starts and stops.
        #[arg(value_enum)]
        level: Level,
    },
    /// Unpair a phone: its key stops working and it is disconnected.
    Remove { device: String },
    /// Let paired phones connect.
    On,
    /// Close the door to every phone; the paired ones are kept.
    Off,
}

#[derive(Clone, Copy, clap::ValueEnum)]
pub(crate) enum Level {
    Full,
    Watch,
}

async fn call(paths: &Paths, request: Request) -> anyhow::Result<MobileStatus> {
    match daemon_call(paths, request).await? {
        Response::Mobile(status) => Ok(status),
        _ => bail!("unexpected response from daemon"),
    }
}

async fn device(paths: &Paths, named: &str) -> anyhow::Result<(String, String)> {
    let status = call(paths, Request::MobileStatus).await?;
    let mut found = status
        .devices
        .into_iter()
        .filter(|d| d.id == named || d.name.eq_ignore_ascii_case(named));
    match (found.next(), found.next()) {
        (Some(one), None) => Ok((one.id, one.name)),
        (None, _) => bail!("no paired phone is called {named}; see `locdev mobile list`"),
        _ => bail!("more than one phone is called {named}: use its id, from `locdev mobile list`"),
    }
}

pub async fn run(command: MobileCommand, paths: &Paths, out: &Output) -> anyhow::Result<ExitCode> {
    match command {
        MobileCommand::Pair { full } => {
            call(paths, Request::MobileEnable { enabled: true }).await?;
            let status = call(paths, Request::MobilePair { full }).await?;
            out.mobile_pairing(&status);
        }
        MobileCommand::List => out.mobile(&call(paths, Request::MobileStatus).await?),
        MobileCommand::Access {
            device: named,
            level,
        } => {
            let (id, name) = device(paths, &named).await?;
            let full = matches!(level, Level::Full);
            call(paths, Request::MobileAccess { id, full }).await?;
            out.message(&format!(
                "{name} can now {}.",
                if full {
                    "edit files and run commands"
                } else {
                    "only see, start and stop"
                }
            ));
        }
        MobileCommand::Remove { device: named } => {
            let (id, name) = device(paths, &named).await?;
            call(paths, Request::MobileRemove { id }).await?;
            out.message(&format!("{name} is no longer paired."));
        }
        MobileCommand::On => {
            call(paths, Request::MobileEnable { enabled: true }).await?;
            out.message("Paired phones can connect. `locdev mobile pair` adds one.");
        }
        MobileCommand::Off => {
            call(paths, Request::MobileEnable { enabled: false }).await?;
            out.message("No phone can connect.");
        }
    }
    Ok(ExitCode::SUCCESS)
}
