//! New packages from the official registries: search, what is known about
//! each one, and the install job. `locdev-deps` talks to the registries.

use locdev_core::deps::{Job, JobKind};
use locdev_core::model::Project;
use locdev_core::packages::{InstallPlan, PackageSearch, PackageSpec, Registry, SignalLevel};
use locdev_core::protocol::{Request, Response};
use locdev_core::{AppError, ErrorCode};
use locdev_deps::add::{self, Exact};
use locdev_deps::registry::FetchError;
use locdev_deps::search;
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

use super::Daemon;
use super::work::{changed, snapshot};
use crate::jobs::{Outcome, Spec};

/// Input of an install job: the versions the user saw, not newer ones.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct AddInput {
    registry: Registry,
    packages: Vec<PackageSpec>,
    dev: bool,
    run_scripts: bool,
    /// The versions come from a plan, which says which ones are exact.
    reviewed: bool,
}

/// At most this many packages in one install.
const MAX: usize = 20;

fn fetch_error(name: &str, error: FetchError) -> AppError {
    match error {
        FetchError::NotFound => AppError::not_found(format!("{name}: {error}")),
        error => AppError::new(ErrorCode::Remote, format!("{name}: {error}")),
    }
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, AppError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|e| AppError::internal(e.to_string()))
}

impl Daemon {
    pub(super) fn needs_network(&self) -> Result<(), AppError> {
        if self.settings.get().network.offline {
            return Err(AppError::new(
                ErrorCode::Conflict,
                "LocDev is in offline mode; turn it off in Settings to do this",
            ));
        }
        Ok(())
    }

    async fn plan_packages(
        &self,
        project: &Project,
        input: &AddInput,
    ) -> Result<(InstallPlan, add::Steps), AppError> {
        self.needs_network()?;
        if input.packages.is_empty() || input.packages.len() > MAX {
            return Err(AppError::invalid(format!(
                "choose from 1 to {MAX} packages"
            )));
        }
        let mut checks = Vec::new();
        for spec in input.packages.clone() {
            let registry = input.registry;
            let name = spec.name.clone();
            let exact = spec.exact || spec.version.is_some() && !input.reviewed;
            let mut check =
                blocking(move || search::check(registry, &spec.name, spec.version.as_deref()))
                    .await?
                    .map_err(|e| fetch_error(&name, e))?;
            check.exact = exact;
            checks.push(check);
        }
        let exact: Vec<Exact> = checks
            .iter()
            .map(|c| Exact {
                name: c.name.clone(),
                version: c.version.clone(),
                pinned: c.exact,
            })
            .collect();
        let (root, asked) = (project.path.clone(), input.clone());
        let steps = blocking(move || {
            let steps = add::steps(&root, asked.registry, &exact, asked.dev, asked.run_scripts);
            steps.map(|mut steps| {
                if let Some(file) = add::other_sources(&root, asked.registry) {
                    steps.warnings.push(format!(
                        "{file} names another source, so the package may not come from the registry checked here."
                    ));
                }
                steps
            })
        })
        .await?
        .map_err(AppError::invalid)?;
        let plan = InstallPlan {
            project: project.name.clone(),
            registry: input.registry,
            packages: checks,
            commands: steps.commands.iter().map(|c| c.argv.clone()).collect(),
            files: steps.files.clone(),
            dev: input.dev,
            run_scripts: input.run_scripts,
            warnings: steps.warnings.clone(),
        };
        Ok((plan, steps))
    }

    fn refuse_blocked(plan: &InstallPlan) -> Result<(), AppError> {
        for package in &plan.packages {
            let blocked = package
                .signals
                .iter()
                .find(|s| s.level == SignalLevel::Blocked);
            if let Some(signal) = blocked {
                return Err(AppError::new(
                    ErrorCode::Conflict,
                    format!("{} isn't installed: {}", package.name, signal.text),
                ));
            }
        }
        Ok(())
    }

    pub(super) async fn package_request(&self, request: Request) -> Result<Response, AppError> {
        match request {
            Request::PackageSearch {
                name,
                registry,
                query,
            } => {
                let project = self.project(&name).await?;
                let registries = add::registries(&project.path);
                let registry = registry.or(registries.first().copied()).ok_or_else(|| {
                    AppError::invalid(format!(
                        "{name} has no file that lists its packages (package.json, composer.json, requirements.txt…)"
                    ))
                })?;
                let query = query.trim().to_string();
                if query.is_empty() {
                    let hits = Vec::new();
                    return Ok(Response::PackageSearch(PackageSearch {
                        registry,
                        registries,
                        hits,
                    }));
                }
                self.needs_network()?;
                let hits = blocking(move || {
                    let declared = add::declared(&project.path, registry);
                    search::search(registry, &query).map(|mut hits| {
                        for hit in &mut hits {
                            hit.installed = declared
                                .iter()
                                .any(|d| add::same_name(registry, d, &hit.name));
                        }
                        hits
                    })
                })
                .await?;
                let hits = match hits {
                    Ok(hits) => hits,
                    Err(FetchError::NotFound) => Vec::new(),
                    Err(error) => return Err(fetch_error(registry.label(), error)),
                };
                Ok(Response::PackageSearch(PackageSearch {
                    registry,
                    registries,
                    hits,
                }))
            }
            Request::PackagePlan {
                name,
                registry,
                packages,
                dev,
                run_scripts,
            } => {
                let project = self.project(&name).await?;
                let input = AddInput {
                    registry,
                    packages,
                    dev,
                    run_scripts,
                    reviewed: false,
                };
                let (plan, _) = self.plan_packages(&project, &input).await?;
                Ok(Response::PackagePlan(plan))
            }
            Request::PackageInstall {
                name,
                registry,
                packages,
                dev,
                run_scripts,
            } => {
                let project = self.project(&name).await?;
                if packages.iter().any(|p| p.version.is_none()) {
                    return Err(AppError::invalid(
                        "each package needs the version that was reviewed",
                    ));
                }
                let input = AddInput {
                    registry,
                    packages,
                    dev,
                    run_scripts,
                    reviewed: true,
                };
                let (plan, _) = self.plan_packages(&project, &input).await?;
                Self::refuse_blocked(&plan)?;
                let (job, created) = self.jobs.enqueue(Spec {
                    kind: JobKind::DepsInstall,
                    project: Some(name.clone()),
                    input: serde_json::to_value(input).unwrap_or_default(),
                    // One package manager at a time in a project.
                    dedup: format!("update:{name}"),
                    automatic: false,
                    max_attempts: 1,
                    not_before: None,
                });
                if !created {
                    return Err(AppError::new(
                        ErrorCode::Conflict,
                        format!(
                            "{name}'s packages are already being changed (job {})",
                            job.id
                        ),
                    ));
                }
                self.job_wake.notify_one();
                Ok(Response::Job { job })
            }
            _ => unreachable!("not a package request"),
        }
    }

    /// The install job.
    pub(super) async fn add_packages(&self, job: &Job, token: &CancellationToken) -> Outcome {
        let fail = |error: String| Outcome::Failed {
            error,
            retry: false,
            after_ms: None,
        };
        let Some(project) = self.job_project(job).await else {
            return fail("the site no longer exists".into());
        };
        let Ok(input) = serde_json::from_value::<AddInput>(job.input.clone()) else {
            return fail("invalid job input".into());
        };
        // Again: the queue may have waited, and a version can be withdrawn.
        let planned = self.plan_packages(&project, &input).await;
        let (plan, steps) = match planned.and_then(|(plan, steps)| {
            Self::refuse_blocked(&plan)?;
            Ok((plan, steps))
        }) {
            Ok(planned) => planned,
            Err(error) => return fail(error.message),
        };
        let before = snapshot(&project.path, &plan.files);
        if let Err(outcome) = self.run_all(job, token, &project, &steps.commands).await {
            return outcome;
        }
        if let Err(error) = add::write_requirements(&project.path, &steps.requirements) {
            return fail(format!("requirements.txt: {error}"));
        }
        let names: Vec<String> = plan
            .packages
            .iter()
            .map(|p| format!("{} {}", p.name, p.version))
            .collect();
        Outcome::Completed(format!(
            "added {}; {}",
            names.join(", "),
            changed(&project.path, &plan.files, &before)
        ))
    }
}
