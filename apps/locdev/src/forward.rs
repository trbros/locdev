//! `locdev forward …`: `.test` addresses for ports of programs LocDev
//! doesn't run.

use std::process::ExitCode;

use anyhow::bail;
use clap::{Args, Subcommand};
use locdev_core::paths::Paths;
use locdev_core::protocol::{Request, Response};

use crate::daemon_call;
use crate::output::Output;

#[derive(Args)]
pub(crate) struct ForwardArgs {
    /// The port something listens on (8001). Without it, lists what is open.
    port: Option<u16>,
    /// Becomes <name>.test. A name already in use takes the new port.
    name: Option<String>,
    #[command(subcommand)]
    command: Option<ForwardCommand>,
}

#[derive(Subcommand)]
enum ForwardCommand {
    /// Ports with a name, and the open ones that could get one.
    #[command(visible_alias = "ls")]
    List {
        /// Also databases and system services.
        #[arg(long)]
        all: bool,
    },
    /// Stop serving a port at <name>.test. What listens there keeps running.
    #[command(visible_alias = "rm")]
    Remove { name: String },
}

pub async fn run(args: ForwardArgs, paths: &Paths, out: &Output) -> anyhow::Result<ExitCode> {
    let (request, all) = match (args.command, args.port) {
        (Some(ForwardCommand::Remove { name }), _) => {
            let name = name.trim_end_matches(".test").to_string();
            daemon_call(paths, Request::ForwardRemove { name: name.clone() }).await?;
            out.message(&format!("{name}.test no longer goes to a port."));
            return Ok(ExitCode::SUCCESS);
        }
        (_, Some(port)) => {
            let name = args.name.map(|n| n.trim_end_matches(".test").to_string());
            (Request::ForwardSet { port, name }, false)
        }
        (Some(ForwardCommand::List { all }), None) => (Request::ForwardList, all),
        (None, None) => (Request::ForwardList, false),
    };
    let Response::Forwards(mut status) = daemon_call(paths, request).await? else {
        bail!("unexpected response from daemon");
    };
    match args.port {
        Some(port) => {
            status.forwards.retain(|f| f.forward.port == port);
            out.forwarded(&status.forwards);
        }
        None => out.forwards(&status, all),
    }
    Ok(ExitCode::SUCCESS)
}
