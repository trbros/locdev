//! `locdev setup`: a project running as its `locdev.toml` says.

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, bail};
use locdev_core::paths::Paths;
use locdev_core::project_file::{NAME, ProjectFile, ProjectFileView, WantedState};
use locdev_core::protocol::{Request, Response};

use crate::output::Output;
use crate::{daemon_call, expect_project, scaffold, site, work};

pub async fn setup(
    paths: &Paths,
    target: Option<String>,
    yes: bool,
    save: bool,
    out: &Output,
) -> anyhow::Result<ExitCode> {
    let folder = target.as_deref().map(PathBuf::from).filter(|p| p.is_dir());
    let folder = match &target {
        None => Some(std::env::current_dir()?),
        Some(_) => folder,
    };
    // A folder may not be a site yet, and may sit inside one that is.
    let registered = match &folder {
        Some(folder) => {
            let folder = folder.canonicalize()?;
            let Response::Projects { projects } = daemon_call(paths, Request::ListProjects).await?
            else {
                bail!("unexpected response from daemon");
            };
            projects
                .into_iter()
                .find(|p| p.project.path.canonicalize().is_ok_and(|p| p == folder))
        }
        None => Some(site::resolve(paths, target).await?),
    };

    if save {
        let site = registered.context("register the folder first: `locdev add`")?;
        let name = site.project.name;
        let view = expect_file(daemon_call(paths, Request::SaveProjectFile { name }).await?)?;
        if out.is_json() {
            out.print_json(&view);
        } else {
            let path = site.project.path.join(NAME);
            println!("{} written:\n", path.display());
            print!("{}", view.file.unwrap_or_default().write());
        }
        return Ok(ExitCode::SUCCESS);
    }

    let root = match &registered {
        Some(site) => site.project.path.clone(),
        None => folder.context("no such folder")?,
    };
    let file = ProjectFile::read(&root)
        .map_err(anyhow::Error::msg)?
        .with_context(|| {
            format!(
                "{} has no {NAME}; `locdev add` registers it, and `locdev setup --save` then writes one",
                root.display()
            )
        })?;
    if !out.is_json() {
        show(&file);
    }
    if !yes {
        work::confirm("Set it up like this?")?;
    }

    let site = match registered {
        Some(site) => site,
        None => {
            let request = Request::AddProject {
                path: std::path::absolute(&root)?,
                name: None,
                command: None,
                port: None,
                auto_start: false,
            };
            expect_project(daemon_call(paths, request).await?)?
        }
    };
    let name = site.project.name;
    let view = expect_file(daemon_call(paths, Request::ProjectFile { name: name.clone() }).await?)?;
    for service in &view.services {
        if service.state == WantedState::Missing {
            out.note(&format!(
                "{} {} isn't installed yet: `locdev service install {}`",
                service.kind.label(),
                service.version,
                service.kind.id()
            ));
        }
    }
    let Response::Terminal(info) =
        daemon_call(paths, Request::SetupProject { name: name.clone() }).await?
    else {
        bail!("unexpected response from daemon");
    };
    let done = scaffold::follow(paths, info.id).await?;
    if done == ExitCode::SUCCESS {
        let request = Request::StartProject { name };
        out.project_added(&expect_project(daemon_call(paths, request).await?)?);
    }
    Ok(done)
}

fn expect_file(response: Response) -> anyhow::Result<ProjectFileView> {
    match response {
        Response::ProjectFile(view) => Ok(view),
        _ => bail!("unexpected response from daemon"),
    }
}

fn show(file: &ProjectFile) {
    let line = |label: &str, value: &str| println!("  {label:<10} {value}");
    if let Some(name) = &file.name {
        line("site", &format!("{name}.test"));
    }
    if let Some(command) = &file.command {
        line("runs", command);
    }
    let pins = [("node", &file.node), ("php", &file.php)];
    for (label, version) in pins {
        if let Some(version) = version {
            line(label, version);
        }
    }
    for (tool, version) in &file.tools {
        line(tool.label(), version);
    }
    for (kind, version) in &file.services {
        line("service", &format!("{} {version}", kind.label()));
    }
    for (id, command) in &file.processes {
        line("process", &format!("{id}: {command}"));
    }
    if let Some(env) = &file.env {
        line("env", &format!("{env} → .env, when there is none"));
    }
    for command in &file.setup {
        line("setup", command);
    }
}
