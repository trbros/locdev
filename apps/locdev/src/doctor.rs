//! `locdev doctor [--fix]`, and the same check the first time LocDev starts
//! on a computer.

use std::io::{BufRead, IsTerminal, Write};
use std::process::ExitCode;

use anyhow::{Context, bail};
use clap::Parser;
use locdev_core::model::{Check, CheckLevel};
use locdev_core::paths::Paths;
use locdev_core::protocol::{Request, Response};
use locdev_ipc::{IpcError, launcher};

use crate::output::Output;
use crate::{Cli, Command, call, run as run_command, unexpected};

pub async fn run(fix: bool, paths: &Paths, out: &Output) -> anyhow::Result<ExitCode> {
    if !fix {
        let checks = checks(paths).await?;
        out.checks(&checks);
        return Ok(verdict(&checks));
    }
    if !std::io::stdin().is_terminal() {
        bail!("--fix asks before each change; run it in a terminal");
    }
    if launcher::ensure_running(paths)
        .await
        .context("could not start the daemon")?
    {
        out.message("daemon started");
    }
    let before = checks(paths).await?;
    let fixes = fixes(&before);
    if fixes.is_empty() {
        out.checks(&before);
        return Ok(verdict(&before));
    }
    for (check, fix) in fixes {
        println!("\n{}: {}", check.label, check.detail);
        // These show their script and ask by themselves.
        if !fix.asks && !confirm(&format!("Run `{}`?", fix.text))? {
            continue;
        }
        // One that fails or is refused doesn't stop the others.
        if let Err(error) = Box::pin(run_command(fix.command, out)).await {
            out.error(&error);
        }
    }
    println!();
    let after = checks(paths).await?;
    out.checks(&after);
    Ok(verdict(&after))
}

/// Shown once, when the daemon starts on a computer for the first time.
pub async fn first_run(paths: &Paths, out: &Output) {
    if let Ok(checks) = checks(paths).await {
        out.first_run(&checks);
    }
}

fn verdict(checks: &[Check]) -> ExitCode {
    match checks.iter().any(|c| c.level == CheckLevel::Error) {
        true => ExitCode::FAILURE,
        false => ExitCode::SUCCESS,
    }
}

async fn checks(paths: &Paths) -> anyhow::Result<Vec<Check>> {
    let daemon = |level, detail: String| Check::new("daemon", "Daemon", level, detail);
    Ok(match call(paths, Request::Status).await {
        Ok(Response::Status(status)) => {
            let mut checks = vec![daemon(
                CheckLevel::Ok,
                format!("running (pid {}, v{})", status.pid, status.version),
            )];
            match call(paths, Request::Doctor).await? {
                Response::Doctor { checks: more } => checks.extend(more),
                other => unexpected(Ok(other))?,
            }
            checks
        }
        Err(IpcError::IncompatibleProtocol { daemon: d, client }) => vec![
            daemon(
                CheckLevel::Error,
                format!("daemon speaks protocol {d}, this CLI speaks {client}"),
            )
            .with_remedy("locdev restart"),
        ],
        Ok(other) => unexpected(Ok(other))?,
        Err(error) => vec![
            daemon(CheckLevel::Error, format!("not reachable: {error}"))
                .with_remedy("locdev start"),
        ],
    })
}

struct Fix {
    text: String,
    command: Command,
    /// It asks for confirmation on its own.
    asks: bool,
}

/// The remedies that are whole LocDev commands, each once. The rest needs a
/// person: a port to free, a file to edit.
fn fixes(checks: &[Check]) -> Vec<(&Check, Fix)> {
    let mut found: Vec<(&Check, Fix)> = Vec::new();
    for check in checks.iter().filter(|c| c.level != CheckLevel::Ok) {
        let Some(text) = check.remedy.as_deref().filter(|r| r.starts_with("locdev ")) else {
            continue;
        };
        if text.contains(['<', '#']) || text.contains("&&") {
            continue;
        }
        // A restart changes nothing until the port is free.
        if text == "locdev restart" || found.iter().any(|(_, f)| f.text == text) {
            continue;
        }
        let Ok(args) = crate::tui::split_args(text) else {
            continue;
        };
        let Some(command) = Cli::try_parse_from(args).ok().and_then(|cli| cli.command) else {
            continue;
        };
        let asks = matches!(command, Command::Dns { .. } | Command::Tls { .. });
        let text = text.to_string();
        found.push((
            check,
            Fix {
                text,
                command,
                asks,
            },
        ));
    }
    found
}

fn confirm(question: &str) -> anyhow::Result<bool> {
    eprint!("{question} [y/N] ");
    std::io::stderr().flush()?;
    let mut answer = String::new();
    std::io::stdin().lock().read_line(&mut answer)?;
    Ok(matches!(answer.trim(), "y" | "Y" | "yes"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_whole_commands_are_run() {
        let check = |level, remedy: &str| Check::new("x", "X", level, "").with_remedy(remedy);
        let checks = [
            check(CheckLevel::Info, "locdev dns install"),
            check(CheckLevel::Info, "locdev tls trust"),
            check(CheckLevel::Warn, "locdev tls trust"),
            check(CheckLevel::Info, r#"locdev park "C:\laragon\www""#),
            check(CheckLevel::Ok, "locdev start"),
            check(CheckLevel::Warn, "locdev restart"),
            check(
                CheckLevel::Warn,
                "locdev remove <name>   # or restore the folder",
            ),
            check(CheckLevel::Warn, "sudo lsof -iTCP:80 -sTCP:LISTEN"),
            check(
                CheckLevel::Error,
                "locdev dns uninstall && locdev dns install",
            ),
        ];
        let found = fixes(&checks);
        let texts: Vec<_> = found
            .iter()
            .map(|(_, f)| (f.text.as_str(), f.asks))
            .collect();
        assert_eq!(
            texts,
            [
                ("locdev dns install", true),
                ("locdev tls trust", true),
                (r#"locdev park "C:\laragon\www""#, false),
            ]
        );
    }
}
