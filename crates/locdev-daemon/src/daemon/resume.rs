//! What was running when an app update stopped the daemon, so that the next
//! one starts exactly that again. Kept in `state/resume.json`, read once.

use std::path::PathBuf;

use locdev_core::model::now_ms;
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use super::Daemon;
use crate::fsutil::write_atomic;

/// An update that never finished must not start sites days later.
const FRESH_MS: u64 = 24 * 3_600_000;

#[derive(Debug, Default, Serialize, Deserialize)]
struct Resume {
    at: u64,
    /// Supervisor keys: `shop`, `shop:dev`, `shop:queue`, `@svc:mysql`.
    running: Vec<String>,
}

/// What a supervisor key names. Tunnels are left out: a site goes back on the
/// internet only when someone asks for it.
#[derive(Debug, PartialEq, Eq)]
enum Target<'a> {
    Service(&'a str),
    Site(&'a str),
    /// A site's helper or auxiliary process.
    Process(&'a str, &'a str),
}

fn target(id: &str) -> Option<Target<'_>> {
    match id.split_once(':') {
        Some(("@svc", name)) => Some(Target::Service(name)),
        Some((site, process)) if !site.starts_with('@') => Some(Target::Process(site, process)),
        None if !id.starts_with('@') => Some(Target::Site(id)),
        _ => None,
    }
}

impl Daemon {
    fn resume_file(&self) -> PathBuf {
        self.paths.data_dir.join("state").join("resume.json")
    }

    /// Before a shutdown: remembers what is running, or, when the stop is for
    /// good, forgets what an earlier one left.
    pub(super) fn remember_running(&self, resume: bool) {
        let file = self.resume_file();
        if !resume {
            let _ = std::fs::remove_file(file);
            return;
        }
        let resume = Resume {
            at: now_ms(),
            running: self.supervisor.running_ids(),
        };
        let saved = serde_json::to_vec_pretty(&resume)
            .map_err(|e| e.to_string())
            .and_then(|raw| write_atomic(&file, &raw).map_err(|e| e.to_string()));
        if let Err(error) = saved {
            warn!(%error, "could not remember the running sites");
        }
    }

    /// Starts what ran before an update; `false` when there is nothing to go
    /// back to, and the start is an ordinary one.
    async fn resume(&self) -> bool {
        let file = self.resume_file();
        let Ok(raw) = std::fs::read(&file) else {
            return false;
        };
        let _ = std::fs::remove_file(&file);
        let Ok(resume) = serde_json::from_slice::<Resume>(&raw) else {
            return false;
        };
        if now_ms().saturating_sub(resume.at) > FRESH_MS {
            return false;
        }
        info!(running = ?resume.running, "starting what ran before the update");

        // Services first (sites need their database), then the sites, then
        // the processes a site doesn't start by itself.
        let targets: Vec<_> = resume.running.iter().filter_map(|id| target(id)).collect();
        for target in &targets {
            if let Target::Service(name) = target
                && let Err(error) = self.start_instance(name).await
            {
                warn!(instance = name, %error, "service instance did not start again");
            }
        }
        for target in &targets {
            if let Target::Site(name) = target {
                self.resume_process(name, None).await;
            }
        }
        for target in &targets {
            if let Target::Process(name, process) = target {
                self.resume_process(name, Some(process)).await;
            }
        }
        true
    }

    async fn resume_process(&self, name: &str, process: Option<&str>) {
        let started = async {
            let project = self.project(name).await?;
            match process {
                None => self.launch(&project).await,
                // Started with the site.
                Some(process)
                    if self
                        .supervisor
                        .is_active(&super::procs::aux_id(name, process)) =>
                {
                    Ok(())
                }
                Some("dev") => self.launch_dev(&project).await,
                Some(process) => self.launch_aux(&project, process).await,
            }
        }
        .await;
        if let Err(error) = started {
            let process = process.unwrap_or("main");
            warn!(project = name, process, %error, "did not start again after the update");
        }
    }

    /// The daemon's first starts: what ran before an update, or else the
    /// services and sites set to start with LocDev.
    pub async fn start_sites(&self) {
        if !self.resume().await {
            self.autostart().await;
        }
    }
}

#[cfg(test)]
mod tests {
    use locdev_core::model::ProcessRole;

    use super::*;

    #[test]
    fn names_what_ran() {
        assert_eq!(target("shop"), Some(Target::Site("shop")));
        assert_eq!(
            target(&ProcessRole::Dev.id("shop")),
            Some(Target::Process("shop", "dev"))
        );
        assert_eq!(target("shop:queue"), Some(Target::Process("shop", "queue")));
        assert_eq!(target("@svc:mysql"), Some(Target::Service("mysql")));
        assert_eq!(target("@tunnel:shop"), None);
    }
}
