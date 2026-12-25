//! The user's `Path` on Windows (`HKCU\Environment`), read and written in the
//! registry itself: `[Environment]::GetEnvironmentVariable` hands it over with
//! `%VARIABLES%` expanded, and saving that back would freeze them.

#[cfg(windows)]
use std::io;
#[cfg(windows)]
use std::path::{Path, PathBuf};

/// `path` with `dir` added (at the end or, with `first`, at the front) or
/// taken out. Every other entry stays as it was, in its order.
#[cfg_attr(not(windows), allow(dead_code))]
fn edited(path: &str, dir: &str, add: bool, first: bool) -> String {
    let kept: Vec<&str> = path.split(';').filter(|d| !d.trim().is_empty()).collect();
    if add && !first && kept.iter().any(|d| same(d, dir)) {
        return path.to_string();
    }
    let mut entries: Vec<&str> = kept.into_iter().filter(|d| !same(d, dir)).collect();
    if add {
        entries.insert(if first { 0 } else { entries.len() }, dir);
    }
    entries.join(";")
}

/// Windows paths ignore case, and an entry may be quoted or end in `\`.
#[cfg_attr(not(windows), allow(dead_code))]
fn same(a: &str, b: &str) -> bool {
    let clean = |s: &str| {
        s.trim()
            .trim_matches('"')
            .trim_end_matches(['\\', '/'])
            .to_lowercase()
    };
    clean(a) == clean(b)
}

/// `%NAME%` replaced through `lookup`; unknown names stay as written.
#[cfg_attr(not(windows), allow(dead_code))]
fn expand(entry: &str, lookup: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = entry;
    while let Some(start) = rest.find('%') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('%') else { break };
        out.push_str(&rest[..start]);
        match lookup(&after[..end]) {
            Some(value) => out.push_str(&value),
            None => out.push_str(&rest[start..start + end + 2]),
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(windows)]
const MACHINE: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment";

/// `ERROR_FILE_NOT_FOUND` as an `HRESULT`: the value doesn't exist.
#[cfg(windows)]
const NOT_FOUND: u32 = 0x8007_0002;

/// The user's `Path` and whether it is an expandable string. `None` when
/// there isn't one; an error when it's there but can't be read, so it is
/// never mistaken for an empty one and overwritten.
#[cfg(windows)]
fn read() -> io::Result<Option<(String, bool)>> {
    use windows_registry::{CURRENT_USER, Type};
    let key = CURRENT_USER.create("Environment")?;
    match key.get_value("Path") {
        Ok(value) => {
            let expandable = value.ty() == Type::ExpandString;
            Ok(Some((String::try_from(value)?, expandable)))
        }
        Err(e) if e.code().0 as u32 == NOT_FOUND => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Whether the user's `Path` has `dir`.
#[cfg(windows)]
pub(crate) fn contains(dir: &Path) -> bool {
    let dir = dir.display().to_string();
    matches!(read(), Ok(Some((path, _))) if path.split(';').any(|d| same(&expand(d, var), &dir)))
}

/// Adds `dir` to the user's `Path` or takes it out.
#[cfg(windows)]
pub(crate) fn change(dir: &Path, add: bool, first: bool) -> io::Result<()> {
    let (path, expandable) = read()?.unwrap_or_else(|| (String::new(), true));
    let new = edited(&path, &dir.display().to_string(), add, first);
    if new == path {
        return Ok(());
    }
    let key = windows_registry::CURRENT_USER.create("Environment")?;
    if expandable {
        key.set_expand_string("Path", &new)?;
    } else {
        key.set_string("Path", &new)?;
    }
    announce();
    Ok(())
}

/// Tells running programs (Explorer, which starts the terminals) that the
/// environment changed. .NET does it after any change to a user variable, also
/// deleting one that isn't there. Without it the change shows at next sign-in.
#[cfg(windows)]
fn announce() {
    let _ = locdev_core::process::command("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "[Environment]::SetEnvironmentVariable('LOCDEV_PATH_CHANGED', $null, 'User')",
        ])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

/// The folders a new terminal looks in: the machine's `Path`, then the
/// user's. This process' own `PATH` is the one from when it started.
#[cfg(windows)]
pub(crate) fn new_terminal_dirs() -> Vec<PathBuf> {
    let machine = windows_registry::LOCAL_MACHINE
        .open(MACHINE)
        .and_then(|key| key.get_string("Path"))
        .unwrap_or_default();
    let user = read().ok().flatten().map(|(p, _)| p).unwrap_or_default();
    [machine, user]
        .iter()
        .flat_map(|p| p.split(';'))
        .map(|d| d.trim().trim_matches('"'))
        .filter(|d| !d.is_empty())
        .map(|d| PathBuf::from(expand(d, var)))
        .collect()
}

#[cfg(windows)]
fn var(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_only_its_own_entry() {
        let dir = r"C:\Users\João\AppData\Local\LocDev";
        let path = r"%USERPROFILE%\go\bin;C:\tools";
        let added = edited(path, dir, true, false);
        assert_eq!(added, format!("{path};{dir}"));
        // Again, also written another way: nothing changes.
        assert_eq!(edited(&added, dir, true, false), added);
        let other = format!(r"{path};{}\", dir.to_uppercase());
        assert_eq!(edited(&other, dir, true, false), other);
        // The front moves it instead of repeating it.
        assert_eq!(edited(&added, dir, true, true), format!("{dir};{path}"));
        assert_eq!(edited(&added, dir, false, false), path);
        assert_eq!(edited("", dir, true, false), dir);
    }

    #[test]
    fn expands_known_variables() {
        let lookup = |name: &str| (name == "HOME").then(|| r"C:\Users\u".to_string());
        assert_eq!(expand(r"%HOME%\bin", lookup), r"C:\Users\u\bin");
        assert_eq!(expand(r"%NOPE%\bin", lookup), r"%NOPE%\bin");
        assert_eq!(expand("100%", lookup), "100%");
    }
}
