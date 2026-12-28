//! `locdev.toml` and terminals in a site's folder. Setting a site up runs
//! in a terminal, so its questions can be answered and nothing is hidden.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use locdev_core::model::{DevServerMode, ProcessRole, Project};
use locdev_core::project_file::{NAME, ProjectFile, ProjectFileView, WantedService, WantedState};
use locdev_core::protocol::{Request, Response};
use locdev_core::scaffold::{Shell, Step, TerminalInfo};
use locdev_core::{AppError, ErrorCode};

use super::Daemon;
use super::terminal::Session;
use crate::fsutil::write_atomic;

/// A command line, through the system's shell as the site's own command.
fn shell_step(label: &str, command: &str, cwd: &Path) -> Step {
    let (program, flag) = if cfg!(windows) {
        ("cmd", "/C")
    } else {
        ("sh", "-c")
    };
    Step {
        label: label.into(),
        program: program.into(),
        args: vec![flag.into(), command.into()],
        cwd: cwd.to_path_buf(),
        env: Vec::new(),
    }
}

/// The interactive shells of this computer, the user's own first.
pub(super) fn shells() -> Vec<Shell> {
    let path = std::env::var("PATH").unwrap_or_default();
    let mut found: Vec<Shell> = Vec::new();
    let mut add = |id: &str, name: &str, program: Option<PathBuf>, args: &[&str]| {
        let known = found.iter().any(|s| s.id == id);
        if let Some(program) = program.filter(|_| !known) {
            found.push(Shell {
                id: id.into(),
                name: name.into(),
                program: program.to_string_lossy().into_owned(),
                args: args.iter().map(|a| a.to_string()).collect(),
            });
        }
    };
    let on_path = |program: &str| locdev_scaffold::tools::find(program, &path);
    if cfg!(windows) {
        let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into()))
            .join("System32");
        let file = |path: PathBuf| path.is_file().then_some(path);
        add(
            "powershell",
            "Windows PowerShell",
            file(system.join("WindowsPowerShell\\v1.0\\powershell.exe")),
            &["-NoLogo"],
        );
        add("pwsh", "PowerShell", on_path("pwsh"), &["-NoLogo"]);
        add("cmd", "Command Prompt", file(system.join("cmd.exe")), &[]);
        // `bash` on the PATH may be WSL's; Git's own is next to `git`.
        let git = on_path("git").and_then(|git| {
            let root = git.parent()?.parent()?;
            file(root.join("bin\\bash.exe"))
        });
        add("git-bash", "Git Bash", git, &["--login", "-i"]);
        add("wsl", "WSL", file(system.join("wsl.exe")), &[]);
    } else {
        if let Some(own) = std::env::var_os("SHELL").map(PathBuf::from)
            && own.is_file()
            && let Some(id) = own.file_name().and_then(|n| n.to_str())
        {
            add(id, id, Some(own.clone()), &[]);
        }
        for id in ["bash", "zsh", "fish", "pwsh", "sh"] {
            add(id, id, on_path(id), &[]);
        }
        add("sh", "sh", Some("/bin/sh".into()), &[]);
    }
    found
}

fn shell(id: Option<&str>, cwd: &Path) -> Result<Step, AppError> {
    let shell = shells()
        .into_iter()
        .find(|s| id.is_none_or(|id| s.id == id))
        .ok_or_else(|| AppError::not_found("that shell isn't on this computer"))?;
    Ok(Step {
        label: shell.name,
        program: shell.program,
        args: shell.args,
        cwd: cwd.to_path_buf(),
        env: Vec::new(),
    })
}

impl Daemon {
    /// What the folder's `locdev.toml` says, over a site about to be added.
    /// A file with a mistake doesn't stop it: `locdev setup` tells.
    pub(super) fn apply_project_file(project: &mut Project, file: ProjectFile) {
        if file.command.is_some() {
            project.command = file.command;
        }
        if file.node.is_some() {
            project.node = file.node;
        }
        if file.php.is_some() {
            project.php = file.php;
        }
        project.tools.extend(file.tools);
        project.secure |= file.secure;
        for (id, command) in file.processes {
            // Recorded, waiting for the user as a detected one does.
            project.processes.entry(id).or_default().command = Some(command);
        }
    }

    async fn project_file(&self, project: &Project) -> ProjectFileView {
        let file = match ProjectFile::read(&project.path) {
            Ok(Some(file)) => file,
            Ok(None) => return ProjectFileView::default(),
            Err(error) => {
                return ProjectFileView {
                    error: Some(error),
                    ..Default::default()
                };
            }
        };
        let installs = self.service_installs(false).await;
        let instances = self.services.list();
        let fits = |version: &str, wanted: &str| {
            wanted == "*" || version == wanted || version.starts_with(&format!("{wanted}."))
        };
        let services = file
            .services
            .iter()
            .map(|(kind, version)| {
                let mut mine = instances
                    .iter()
                    .filter(|i| i.kind == *kind && fits(&i.version, version))
                    .peekable();
                let state = if mine.peek().is_some() {
                    match mine.any(|i| self.supervisor.is_active(&super::services::svc_id(&i.name)))
                    {
                        true => WantedState::Running,
                        false => WantedState::Stopped,
                    }
                } else if installs
                    .iter()
                    .any(|i| i.kind == *kind && fits(&i.version, version))
                {
                    WantedState::Installed
                } else {
                    WantedState::Missing
                };
                WantedService {
                    kind: *kind,
                    version: version.clone(),
                    state,
                }
            })
            .collect();
        let creates_env = file
            .env
            .as_ref()
            .is_some_and(|e| project.path.join(e).is_file())
            && !project.path.join(".env").exists();
        ProjectFileView {
            file: Some(file),
            error: None,
            services,
            creates_env,
        }
    }

    /// The environment the site's own commands get.
    async fn command_env(&self, project: &Project) -> Result<Vec<(String, String)>, AppError> {
        self.runtimes.wait_detected().await;
        let (mut env, _) = self.shared_env(project, ProcessRole::Main);
        env.extend(self.runtimes.env_for(project)?);
        self.adapter_env(project, project.port, &mut env);
        Ok(env)
    }

    /// Opens a terminal in the site's folder: `command`, or the user's shell.
    pub(super) async fn project_terminal(
        &self,
        name: &str,
        command: Option<String>,
        shell_id: Option<String>,
    ) -> Result<TerminalInfo, AppError> {
        let project = self.project(name).await?;
        let env = self.command_env(&project).await?;
        let step = match command.as_deref().map(str::trim).filter(|c| !c.is_empty()) {
            Some(command) => shell_step(command, command, &project.path),
            None => shell(shell_id.as_deref(), &project.path)?,
        };
        let me = self.me()?;
        let session = self.terminals.open(format!("{name}: {}", step.label), 1)?;
        let info = session.info();
        tokio::spawn(async move {
            let code = me.run_steps(&session, &[step], 0, &env).await;
            session.finish(code);
        });
        Ok(info)
    }

    async fn setup_project(&self, name: &str) -> Result<TerminalInfo, AppError> {
        let project = self.project(name).await?;
        let view = self.project_file(&project).await;
        if let Some(error) = view.error {
            return Err(AppError::invalid(error));
        }
        let Some(file) = view.file.clone() else {
            return Err(AppError::not_found(format!(
                "{} has no {NAME} (`locdev setup --save` writes one)",
                project.path.display()
            )));
        };
        {
            let mut registry = self.registry.lock().await;
            let project = registry.get_mut(name)?;
            Self::apply_project_file(project, file.clone());
            for id in file.processes.keys() {
                if let Some(process) = project.processes.get_mut(id) {
                    process.mode = DevServerMode::Auto;
                }
            }
            self.commit(&registry)?;
        }
        // Gives a port to the processes that take one.
        for id in file.processes.keys() {
            let request = Request::SetProcess {
                name: name.into(),
                process: id.clone(),
                mode: Some(DevServerMode::Auto),
                command: None,
                label: None,
            };
            self.procs_request(request).await?;
        }
        let me = self.me()?;
        let session = self
            .terminals
            .open(format!("Set up {name}"), file.setup.len())?;
        let info = session.info();
        let name = name.to_string();
        tokio::spawn(async move {
            let code = me.run_setup(&session, &name, &view).await;
            session.finish(code);
        });
        Ok(info)
    }

    async fn run_setup(
        self: &Arc<Self>,
        session: &Arc<Session>,
        name: &str,
        view: &ProjectFileView,
    ) -> Option<i32> {
        let file = view.file.as_ref()?;
        let fail = |error: AppError| {
            session.note(&error.message);
            None
        };
        let project = match self.project(name).await {
            Ok(project) => project,
            Err(e) => return fail(e),
        };
        if view.creates_env
            && let Some(from) = &file.env
        {
            match std::fs::copy(project.path.join(from), project.path.join(".env")) {
                Ok(_) => session.note(&format!(".env copied from {from}")),
                Err(e) => return fail(e.into()),
            }
        }
        for service in &view.services {
            let label = service.kind.label();
            let made = match service.state {
                WantedState::Running => Ok(format!("{label} is running")),
                WantedState::Stopped => {
                    let mine = self.services.list().into_iter().find(|i| {
                        i.kind == service.kind
                            && (service.version == "*"
                                || i.version == service.version
                                || i.version.starts_with(&format!("{}.", service.version)))
                    });
                    match mine {
                        Some(i) => self
                            .start_instance(&i.name)
                            .await
                            .map(|()| format!("{label} started ({})", i.name)),
                        None => Ok(format!("{label} was removed")),
                    }
                }
                WantedState::Installed => {
                    let taken = self.services.list();
                    let id = service.kind.id();
                    let free = |n: &String| !taken.iter().any(|i| i.name == *n);
                    let instance = [id.to_string(), format!("{name}-{id}")]
                        .into_iter()
                        .find(free)
                        .unwrap_or_else(|| format!("{id}-{}", locdev_core::model::now_ms()));
                    let request = Request::CreateInstance {
                        name: instance.clone(),
                        kind: service.kind,
                        version: Some(service.version.clone()).filter(|v| v != "*"),
                        port: None,
                        autostart: true,
                    };
                    Box::pin(self.services_request(request))
                        .await
                        .map(|_| format!("{label} created and started ({instance})"))
                }
                WantedState::Missing => {
                    let version = match service.version.as_str() {
                        "*" => String::new(),
                        v => format!(" {v}"),
                    };
                    Err(AppError::new(
                        ErrorCode::NotRunnable,
                        format!(
                            "{label}{version} isn't installed: `locdev service install {}{version}`, then set up again",
                            service.kind.id()
                        ),
                    ))
                }
            };
            match made {
                Ok(text) => session.note(&text),
                Err(e) => return fail(e),
            }
        }
        let env = match self.command_env(&project).await {
            Ok(env) => env,
            Err(e) => return fail(e),
        };
        let steps: Vec<Step> = file
            .setup
            .iter()
            .map(|c| shell_step("Setup", c, &project.path))
            .collect();
        let code = self.run_steps(session, &steps, 0, &env).await;
        if code == Some(0) {
            session.set_site(name.to_string());
        }
        code
    }

    /// The site as a file: what it runs, its versions, services and
    /// processes. Setup commands are the user's to write.
    async fn save_project_file(&self, name: &str) -> Result<ProjectFileView, AppError> {
        let project = self.project(name).await?;
        let path = project.path.join(NAME);
        if path.exists() {
            return Err(AppError::new(
                ErrorCode::AlreadyExists,
                format!("{} exists; edit it, or delete it first", path.display()),
            ));
        }
        let engines: Vec<_> = self
            .site_connections(&project)
            .into_iter()
            .filter(|c| !c.public.remote)
            .filter_map(|c| c.public.port)
            .collect();
        let services = self
            .services
            .list()
            .into_iter()
            .filter(|i| engines.contains(&i.port))
            .map(|i| {
                let major = i.version.split('.').next().unwrap_or("*").to_string();
                (i.kind, major)
            })
            .collect();
        let has = |f: &str| project.path.join(f).is_file();
        let mut setup = Vec::new();
        if has("composer.json") {
            setup.push("composer install".to_string());
        }
        let manager = [
            ("pnpm-lock.yaml", "pnpm install"),
            ("yarn.lock", "yarn install"),
            ("bun.lock", "bun install"),
            ("package.json", "npm install"),
        ];
        setup.extend(
            manager
                .iter()
                .find(|(f, _)| has(f))
                .map(|(_, c)| c.to_string()),
        );
        let file = ProjectFile {
            name: Some(project.name.clone()),
            command: project.command.clone(),
            node: project.node.clone(),
            php: project.php.clone(),
            secure: project.secure,
            env: Some(".env.example".to_string()).filter(|e| has(e)),
            setup,
            tools: project.tools.clone(),
            services,
            processes: project
                .processes
                .iter()
                .filter(|(_, p)| p.mode == DevServerMode::Auto)
                .filter_map(|(id, p)| Some((id.clone(), p.command.clone()?)))
                .collect(),
        };
        write_atomic(&path, file.write().as_bytes())?;
        Ok(self.project_file(&project).await)
    }

    pub(super) async fn project_file_request(
        &self,
        request: Request,
    ) -> Result<Response, AppError> {
        match request {
            Request::ProjectFile { name } => {
                let project = self.project(&name).await?;
                Ok(Response::ProjectFile(self.project_file(&project).await))
            }
            Request::SaveProjectFile { name } => {
                Ok(Response::ProjectFile(self.save_project_file(&name).await?))
            }
            Request::SetupProject { name } => {
                Ok(Response::Terminal(self.setup_project(&name).await?))
            }
            Request::ProjectTerminal {
                name,
                command,
                shell,
            } => Ok(Response::Terminal(
                self.project_terminal(&name, command, shell).await?,
            )),
            _ => unreachable!("routed here"),
        }
    }
}
