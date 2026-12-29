//! The app's own updates, through the Tauri updater: a `latest.json` from
//! LocDev's GitHub releases whose files are signed with the key in
//! tauri.conf.json (the plugin refuses anything else). The UI only names a
//! release tag; the address is built here.

use std::sync::Mutex;

use locdev_core::paths::Paths;
use locdev_core::update::valid_tag;
use locdev_ipc::launcher;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Url};
use tauri_plugin_updater::{Updater, UpdaterExt};
use time::format_description::well_known::Rfc3339;

use crate::CommandError;

/// Must match the endpoint in tauri.conf.json.
pub(crate) const RELEASES: &str = "https://github.com/trbros/locdev/releases";

/// One install at a time.
static INSTALLING: Mutex<bool> = Mutex::new(false);

#[derive(Debug, Serialize)]
pub struct AppUpdate {
    /// This app's version.
    current: String,
    /// The daemon/CLI inside this app (they ship together).
    bundled_daemon: &'static str,
    /// The offered version; `None` = nothing newer (or that release has no
    /// updater files).
    version: Option<String>,
    date: Option<String>,
    notes: Option<String>,
    /// Going back to an earlier release.
    downgrade: bool,
    /// Whether this copy can replace itself; `reason` says why not.
    can_install: bool,
    /// `development_build` or `unknown_install` (the UI words it).
    reason: Option<&'static str>,
    /// Installing asks for the administrator password: a `.deb` or `.rpm`
    /// goes in through the system's package tool (`pkexec dpkg -i`/`rpm -U`).
    asks_password: bool,
    /// The release page, to download by hand.
    page: String,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum Stage {
    Downloading,
    /// The sites and the daemon.
    Stopping,
    Installing,
}

#[derive(Clone, Serialize)]
struct Progress {
    stage: Stage,
    downloaded: u64,
    total: Option<u64>,
}

fn other(message: impl ToString) -> CommandError {
    CommandError::Other {
        message: message.to_string(),
    }
}

/// Whether this copy came from LocDev's `.deb` or `.rpm` (the bundler marks
/// the binary): the updater then installs the release's package of the same
/// kind with the system's package tool.
fn linux_package() -> bool {
    use tauri::utils::{config::BundleType, platform::bundle_type};
    cfg!(target_os = "linux") && matches!(bundle_type(), Some(BundleType::Deb | BundleType::Rpm))
}

/// Why this copy can't update itself, if it can't.
fn blocker() -> Option<&'static str> {
    if cfg!(debug_assertions) {
        return Some("development_build");
    }
    // On Linux the updater replaces an AppImage or installs a package; a copy
    // that is neither (built by hand) would be taken for an AppImage.
    if cfg!(target_os = "linux") && !linux_package() && std::env::var_os("APPIMAGE").is_none() {
        return Some("unknown_install");
    }
    None
}

fn blocked(reason: &str) -> CommandError {
    other(match reason {
        "development_build" => "this is a development build; updates are for installed copies",
        _ => {
            "this copy wasn't installed from LocDev's package or AppImage: download the new version from the release page"
        }
    })
}

/// The latest release, or exactly `tag` (allowed to be older: a rollback).
fn updater(app: &AppHandle, tag: Option<&str>) -> Result<Updater, CommandError> {
    let mut builder = app.updater_builder();
    if let Some(tag) = tag {
        if !valid_tag(tag) {
            return Err(other(format!("not a release tag: {tag}")));
        }
        let url = Url::parse(&format!("{RELEASES}/download/{tag}/latest.json")).map_err(other)?;
        builder = builder
            .endpoints(vec![url])
            .map_err(other)?
            .version_comparator(|current, update| update.version != current);
    }
    builder.build().map_err(other)
}

fn page(tag: Option<&str>) -> String {
    match tag {
        Some(tag) => format!("{RELEASES}/tag/{tag}"),
        None => format!("{RELEASES}/latest"),
    }
}

#[tauri::command]
pub async fn app_update_check(
    app: AppHandle,
    tag: Option<String>,
) -> Result<AppUpdate, CommandError> {
    let current = app.package_info().version.to_string();
    let found = updater(&app, tag.as_deref())?
        .check()
        .await
        .map_err(|e| other(format!("couldn't check for updates: {e}")))?;
    let reason = blocker();
    Ok(match found {
        Some(update) => AppUpdate {
            downgrade: locdev_core::update::is_newer(&current, &update.version),
            current,
            bundled_daemon: env!("CARGO_PKG_VERSION"),
            version: Some(update.version.clone()),
            // RFC 3339, which the UI's `new Date()` reads; the date's
            // Display (`2026-11-24 22:51:12.62 +00:00:00`) showed "Invalid Date".
            date: update.date.and_then(|d| d.format(&Rfc3339).ok()),
            notes: update.body.clone(),
            can_install: reason.is_none(),
            reason,
            asks_password: linux_package(),
            page: page(tag.as_deref()),
        },
        None => AppUpdate {
            current,
            bundled_daemon: env!("CARGO_PKG_VERSION"),
            version: None,
            date: None,
            notes: None,
            downgrade: false,
            can_install: reason.is_none(),
            reason,
            asks_password: linux_package(),
            page: page(tag.as_deref()),
        },
    })
}

/// Downloads, checks the signature and installs (the same release the
/// check offered: it's fetched again here, never taken from the UI).
/// Progress goes out as `app-update-progress`.
///
/// With `restart`, the user asked for the update now: the sites and the
/// daemon stop once the download is in, and the new version opens and starts
/// again what was running. Without it (automatic installs) nothing stops, and
/// the new version runs after `app_restart`. Windows always takes the first
/// path: its installer replaces the running `locdevd.exe` and closes the app.
#[tauri::command]
pub async fn app_update_install(
    app: AppHandle,
    tag: Option<String>,
    restart: bool,
) -> Result<String, CommandError> {
    if let Some(reason) = blocker() {
        return Err(blocked(reason));
    }
    {
        let mut busy = INSTALLING.lock().unwrap();
        if *busy {
            return Err(other("an update is already being installed"));
        }
        *busy = true;
    }
    let result = install(&app, tag.as_deref(), restart || cfg!(windows)).await;
    *INSTALLING.lock().unwrap() = false;
    let version = result?;
    if restart {
        app.restart();
    }
    Ok(version)
}

async fn install(app: &AppHandle, tag: Option<&str>, stop: bool) -> Result<String, CommandError> {
    let report = |stage, downloaded, total| {
        let _ = app.emit(
            "app-update-progress",
            Progress {
                stage,
                downloaded,
                total,
            },
        );
    };
    let update = updater(app, tag)?
        .check()
        .await
        .map_err(|e| other(format!("couldn't check for updates: {e}")))?
        .ok_or_else(|| other("that release has no update for this system"))?;
    let mut downloaded = 0u64;
    let package = update
        .download(
            |chunk, total| {
                downloaded += chunk as u64;
                report(Stage::Downloading, downloaded, total);
            },
            || {},
        )
        .await
        .map_err(|e| other(format!("the update failed: {e}")))?;

    // The sites were up until here. If anything below fails, the daemon goes
    // back up with them.
    let paths = Paths::resolve()?;
    let mut stopped = Ok(false);
    if stop {
        report(Stage::Stopping, 0, None);
        stopped = launcher::stop_for_update(&paths).await;
    }
    let was_running = !matches!(stopped, Ok(false));
    let version = update.version.clone();
    let result = match stopped {
        Err(e) => Err(other(format!("the daemon didn't stop: {e}"))),
        Ok(_) => {
            report(Stage::Installing, 0, None);
            // It may wait for the administrator password.
            tauri::async_runtime::spawn_blocking(move || update.install(package))
                .await
                .map_err(other)
                .and_then(|r| r.map_err(|e| other(format!("the update failed: {e}"))))
        }
    };
    if let Err(error) = result {
        if was_running {
            let _ = launcher::ensure_running(&paths).await;
        }
        return Err(error);
    }
    Ok(version)
}

/// Restarts into the installed version. The daemon is stopped first so the
/// new app starts the daemon it ships, and with it the sites that were
/// running.
#[tauri::command]
pub async fn app_restart(app: AppHandle, restart_daemon: bool) -> Result<(), CommandError> {
    if restart_daemon && let Ok(paths) = Paths::resolve() {
        let _ = launcher::stop_for_update(&paths).await;
    }
    app.restart();
}
