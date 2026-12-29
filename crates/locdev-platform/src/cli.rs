//! The `locdev` command for the terminal, when the CLI ships inside the app.
//! Per user, no administrator rights:
//!
//! - Linux and macOS: a two-line script at `~/.local/bin/locdev` that runs
//!   the CLI bundled with the app (a script, not a symlink, so moving the app
//!   only needs the link made again, and the marker fits in it).
//! - Windows: the app's own folder, where `locdev.exe` is, on the user's
//!   `Path`. No script in between: a `.cmd` isn't found by Git Bash, breaks on
//!   folders with accents (`cmd` reads it in the OEM code page) and asks
//!   "Terminate batch job (Y/N)?" on Ctrl+C.
//!
//! A `.deb`/`.rpm` install already puts `locdev` in `/usr/bin`, and the
//! standalone archive is unpacked wherever the user wants: then there is
//! nothing to do. An existing `locdev` that isn't ours is never replaced.

use std::io;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde::Serialize;

use crate::MARKER;

const BIN: &str = if cfg!(windows) {
    "locdev.exe"
} else {
    "locdev"
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CliStatus {
    /// The CLI next to the app, when there is one.
    pub bundled: Option<PathBuf>,
    /// What `locdev --version` of that CLI says.
    pub version: Option<String>,
    /// The `locdev` a new terminal would run (first on `PATH`).
    pub on_path: Option<PathBuf>,
    /// LocDev's own link, when it exists.
    pub link: Option<PathBuf>,
    /// Where the link goes (shown before creating it).
    pub link_path: Option<PathBuf>,
    /// Whether the link's folder is on `PATH` (otherwise the shell needs it).
    pub link_dir_on_path: bool,
    /// Something else already sits where the link would go.
    pub conflict: bool,
}

/// The CLI shipped next to the running executable (the app's sidecar).
pub fn bundled() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .map(|dir| dir.join(BIN))
        .filter(|p| p.is_file())
}

/// The version of the CLI shipped with LocDev, or else of the one a terminal
/// would run.
pub fn version() -> Option<String> {
    version_of(&bundled().or_else(which)?)
}

pub fn status(bundled: Option<&Path>) -> CliStatus {
    let link_path = link_path(bundled);
    let ours = link_path.as_deref().filter(|p| is_link(p));
    let link_dir_on_path = if cfg!(windows) {
        ours.is_some()
    } else {
        link_path
            .as_deref()
            .and_then(Path::parent)
            .is_some_and(|dir| path_dirs().iter().any(|d| same(d, dir)))
    };
    CliStatus {
        bundled: bundled.map(Path::to_path_buf),
        version: bundled.and_then(version_of),
        on_path: which(),
        link: ours.map(Path::to_path_buf),
        link_path: link_path.clone(),
        link_dir_on_path,
        conflict: !cfg!(windows) && link_path.is_some_and(|p| p.exists() && !is_ours(&p)),
    }
}

/// Creates (or points again) LocDev's link to `cli`.
#[cfg(not(windows))]
pub fn install(cli: &Path) -> io::Result<()> {
    let path =
        link_path(None).ok_or_else(|| io::Error::other("no home folder to put the link in"))?;
    if path.exists() && !is_ours(&path) {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!(
                "{} exists and wasn't made by LocDev; it is left as it is",
                path.display()
            ),
        ));
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, script(cli))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

/// Puts the folder of `cli` on the user's `Path`.
#[cfg(windows)]
pub fn install(cli: &Path) -> io::Result<()> {
    let dir = cli
        .parent()
        .ok_or_else(|| io::Error::other("the CLI has no folder"))?;
    crate::winpath::change(dir, true, false)?;
    remove_cmd()
}

/// Removes LocDev's link.
#[cfg(not(windows))]
pub fn uninstall(_cli: Option<&Path>) -> io::Result<()> {
    match link_path(None) {
        Some(path) if is_ours(&path) => std::fs::remove_file(&path),
        _ => Ok(()),
    }
}

/// Takes the folder of `cli` off the user's `Path`.
#[cfg(windows)]
pub fn uninstall(cli: Option<&Path>) -> io::Result<()> {
    if let Some(dir) = cli.and_then(Path::parent) {
        crate::winpath::change(dir, false, false)?;
    }
    remove_cmd()
}

/// The link the Windows app makes by itself when it opens, as installers of
/// command-line tools do there. Not when the user took it away before (the
/// `declined` file), nor when a terminal already finds another `locdev`.
pub fn install_by_default(cli: &Path, declined: &Path) -> io::Result<()> {
    if !cfg!(windows) || declined.exists() || link_path(Some(cli)).is_some_and(|p| is_link(&p)) {
        return Ok(());
    }
    // Up to 0.19.2 the link was a `locdev.cmd`: that one is replaced.
    match which() {
        Some(found) if !is_ours(&found) => Ok(()),
        _ => install(cli),
    }
}

/// `locdev.cmd` and its folder, from LocDev 0.19.2 and earlier.
#[cfg(windows)]
fn remove_cmd() -> io::Result<()> {
    let Some(local) = std::env::var_os("LOCALAPPDATA") else {
        return Ok(());
    };
    let dir = PathBuf::from(local).join("LocDev").join("bin");
    let cmd = dir.join("locdev.cmd");
    if is_ours(&cmd) {
        std::fs::remove_file(&cmd)?;
        // Only when nothing else is in it.
        let _ = std::fs::remove_dir(&dir);
        crate::winpath::change(&dir, false, false)?;
    }
    Ok(())
}

/// The script, or on Windows the folder that goes on the `Path`.
fn link_path(cli: Option<&Path>) -> Option<PathBuf> {
    if cfg!(windows) {
        cli?.parent().map(Path::to_path_buf)
    } else {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/bin/locdev"))
    }
}

/// Whether the link is in place.
fn is_link(path: &Path) -> bool {
    #[cfg(windows)]
    return crate::winpath::contains(path);
    #[cfg(not(windows))]
    is_ours(path)
}

fn is_ours(path: &Path) -> bool {
    std::fs::read_to_string(path).is_ok_and(|s| s.contains(MARKER))
}

#[cfg(not(windows))]
fn script(cli: &Path) -> String {
    // Single quotes keep the path literal; a quote inside is closed,
    // escaped and reopened.
    let quoted = cli.display().to_string().replace('\'', r"'\''");
    format!(
        "#!/bin/sh\n# {MARKER}. Remove it from LocDev: Settings > About.\nexec '{quoted}' \"$@\"\n"
    )
}

fn path_dirs() -> Vec<PathBuf> {
    #[cfg(windows)]
    return crate::winpath::new_terminal_dirs();
    #[cfg(not(windows))]
    std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default()
}

fn same(a: &Path, b: &Path) -> bool {
    a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// The `locdev` a terminal would find first.
fn which() -> Option<PathBuf> {
    let names: &[&str] = if cfg!(windows) {
        &["locdev.exe", "locdev.cmd"]
    } else {
        &["locdev"]
    };
    path_dirs()
        .into_iter()
        .flat_map(|dir| names.iter().map(move |n| dir.join(n)))
        .find(|p| p.is_file())
}

/// `locdev --version` prints `locdev 0.7.0`.
fn version_of(cli: &Path) -> Option<String> {
    let output = locdev_core::process::command(cli)
        .arg("--version")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    text.split_whitespace().nth(1).map(str::to_string)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn the_script_runs_the_bundled_cli_literally() {
        let s = script(Path::new("/opt/Loc Dev/it's/locdev"));
        assert!(s.starts_with("#!/bin/sh\n"));
        assert!(s.contains(MARKER));
        assert!(s.contains(r#"exec '/opt/Loc Dev/it'\''s/locdev' "$@""#));
    }

    #[test]
    fn only_marked_files_are_ours() {
        let dir = tempfile::tempdir().unwrap();
        let mine = dir.path().join("mine");
        let theirs = dir.path().join("theirs");
        std::fs::write(&mine, script(Path::new("/x/locdev"))).unwrap();
        std::fs::write(&theirs, "#!/bin/sh\nexec something\n").unwrap();
        assert!(is_ours(&mine));
        assert!(!is_ours(&theirs));
        assert!(!is_ours(&dir.path().join("missing")));
    }
}
