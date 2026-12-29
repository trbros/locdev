//! Reading and editing a site's files, for the app on the phone (the
//! computer has editors). Paths never leave the site's folder, not even
//! through a symbolic link.

use std::path::{Component, Path, PathBuf};

use base64::Engine;
use locdev_core::mobile::{SiteFile, SiteFileText};
use locdev_core::{AppError, ErrorCode};

use crate::fsutil::write_atomic;

const MAX_BYTES: u64 = 1024 * 1024;
/// With base64 it fits in the 8 MB the phone takes at once.
const MAX_DATA: u64 = 5 * 1024 * 1024;
const MAX_ENTRIES: usize = 2000;

fn version(bytes: &[u8]) -> String {
    super::mobile::hex(&super::mobile::sha256(bytes))
}

fn modified(meta: &std::fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |at| at.as_millis() as u64)
}

/// The real path of `path` in the site; its last part may not exist yet.
fn resolve(root: &Path, path: &str) -> Result<PathBuf, AppError> {
    let relative = Path::new(path);
    let plain = |c: Component| matches!(c, Component::Normal(_) | Component::CurDir);
    if path.contains(['\\', '\0', ':']) || !relative.components().all(plain) {
        return Err(AppError::invalid("the path must stay in the site's folder"));
    }
    let root = root.canonicalize()?;
    let target = root.join(relative);
    let real = match target.canonicalize() {
        Ok(real) => real,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            // A link to nowhere would be followed when written.
            if target.symlink_metadata().is_ok() {
                return Err(AppError::invalid("the path is a broken link"));
            }
            let parent = target.parent().unwrap_or(&root).canonicalize()?;
            parent.join(target.file_name().unwrap_or_default())
        }
        Err(e) => return Err(e.into()),
    };
    if !real.starts_with(&root) {
        return Err(AppError::invalid("the path must stay in the site's folder"));
    }
    // Hooks there run commands; Git has requests of its own.
    if real.strip_prefix(&root).is_ok_and(|p| {
        p.components()
            .any(|c| c.as_os_str().eq_ignore_ascii_case(".git"))
    }) {
        return Err(AppError::invalid("the .git folder can't be opened here"));
    }
    Ok(real)
}

pub fn list(root: &Path, path: &str) -> Result<Vec<SiteFile>, AppError> {
    let mut files: Vec<SiteFile> = std::fs::read_dir(resolve(root, path)?)?
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let meta = std::fs::metadata(entry.path()).ok()?;
            (name != ".git").then(|| SiteFile {
                name,
                dir: meta.is_dir(),
                size: if meta.is_dir() { 0 } else { meta.len() },
                modified: modified(&meta),
            })
        })
        .collect();
    files.sort_by_key(|f| (!f.dir, f.name.to_lowercase()));
    files.truncate(MAX_ENTRIES);
    Ok(files)
}

fn bytes(root: &Path, path: &str, max: u64) -> Result<Vec<u8>, AppError> {
    let real = resolve(root, path)?;
    let meta = std::fs::metadata(&real)?;
    if !meta.is_file() {
        return Err(AppError::invalid(format!("{path} isn't a file")));
    }
    if meta.len() > max {
        let mb = max / 1024 / 1024;
        return Err(AppError::invalid(format!("{path} is larger than {mb} MB")));
    }
    Ok(std::fs::read(&real)?)
}

/// The contents in base64, and their version.
pub fn data(root: &Path, path: &str) -> Result<(String, String), AppError> {
    let bytes = bytes(root, path, MAX_DATA)?;
    let text = base64::engine::general_purpose::STANDARD.encode(&bytes);
    Ok((text, version(&bytes)))
}

pub fn read(root: &Path, path: &str) -> Result<SiteFileText, AppError> {
    let bytes = bytes(root, path, MAX_BYTES)?;
    let version = version(&bytes);
    let text = String::from_utf8(bytes)
        .ok()
        .filter(|t| !t.contains('\0'))
        .ok_or_else(|| AppError::invalid(format!("{path} isn't a text file")))?;
    Ok(SiteFileText {
        path: path.into(),
        text,
        version,
    })
}

/// Folders of installed packages and builds: never what someone looks for.
const SKIPPED: [&str; 8] = [
    ".git",
    "node_modules",
    "vendor",
    ".next",
    ".nuxt",
    ".venv",
    "target",
    "dist",
];
const MAX_FOUND: usize = 100;
const MAX_LOOKED: usize = 50_000;

/// Files whose path has every word of `query`, the shortest paths first.
/// `name` is the path from the site's folder. Links aren't followed.
pub fn find(root: &Path, query: &str) -> Result<Vec<SiteFile>, AppError> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    let mut found = Vec::new();
    if words.is_empty() {
        return Ok(found);
    }
    let mut folders = std::collections::VecDeque::from([(root.canonicalize()?, String::new())]);
    let mut looked = 0;
    'all: while let Some((folder, prefix)) = folders.pop_front() {
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            looked += 1;
            if looked > MAX_LOOKED || found.len() >= MAX_FOUND {
                break 'all;
            }
            let (Ok(name), Ok(kind)) = (entry.file_name().into_string(), entry.file_type()) else {
                continue;
            };
            let path = format!("{prefix}{name}");
            if kind.is_dir() {
                if !SKIPPED.contains(&name.as_str()) {
                    folders.push_back((entry.path(), format!("{path}/")));
                }
            } else if kind.is_file() {
                let lower = path.to_lowercase();
                if words.iter().all(|w| lower.contains(w)) {
                    let meta = entry.metadata().ok();
                    found.push(SiteFile {
                        name: path,
                        dir: false,
                        size: meta.as_ref().map_or(0, |m| m.len()),
                        modified: meta.as_ref().map_or(0, modified),
                    });
                }
            }
        }
    }
    found.sort_by_key(|f| (f.name.len(), f.name.clone()));
    Ok(found)
}

/// An entry itself: neither the site's folder nor where a link leads.
fn entry(root: &Path, path: &str) -> Result<PathBuf, AppError> {
    let relative = Path::new(path);
    let name = relative
        .file_name()
        .ok_or_else(|| AppError::invalid("the site's own folder can't be changed here"))?;
    let parent = relative.parent().and_then(Path::to_str).unwrap_or_default();
    // Also refuses `.git` itself.
    let real = resolve(root, parent)?.join(name);
    if name.eq_ignore_ascii_case(".git") || path.contains(['\\', ':']) {
        return Err(AppError::invalid("this entry can't be changed here"));
    }
    Ok(real)
}

pub fn create_folder(root: &Path, path: &str) -> Result<(), AppError> {
    Ok(std::fs::create_dir(entry(root, path)?)?)
}

pub fn rename(root: &Path, path: &str, to: &str) -> Result<(), AppError> {
    let (from, new) = (entry(root, path)?, entry(root, to)?);
    if new.symlink_metadata().is_ok() {
        return Err(AppError::new(
            ErrorCode::Conflict,
            format!("{to} exists already"),
        ));
    }
    Ok(std::fs::rename(from, new)?)
}

/// A folder only goes when it's empty: a slip on a phone's screen can't take
/// a whole project with it.
pub fn delete(root: &Path, path: &str) -> Result<(), AppError> {
    let real = entry(root, path)?;
    let kind = real.symlink_metadata()?.file_type();
    if kind.is_dir() {
        if std::fs::read_dir(&real)?.next().is_some() {
            return Err(AppError::invalid(format!("{path} isn't empty")));
        }
        return Ok(std::fs::remove_dir(real)?);
    }
    Ok(std::fs::remove_file(real)?)
}

/// Writes over the version that was read, or a new file when `before` is
/// `None`; anything else is a conflict and nothing is written.
pub fn write(
    root: &Path,
    path: &str,
    text: &str,
    before: Option<&str>,
) -> Result<SiteFileText, AppError> {
    if text.len() as u64 > MAX_BYTES {
        return Err(AppError::invalid("the text is larger than 1 MB"));
    }
    let real = resolve(root, path)?;
    let now = match std::fs::read(&real) {
        Ok(bytes) => Some(version(&bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.into()),
    };
    if now.as_deref() != before {
        let why = match (&now, before) {
            (Some(_), None) => "exists already",
            (None, _) => "was deleted on the computer",
            _ => "changed on the computer since it was opened",
        };
        return Err(AppError::new(
            ErrorCode::Conflict,
            format!("{path} {why}; open it again"),
        ));
    }
    let permissions = std::fs::metadata(&real).ok().map(|m| m.permissions());
    write_atomic(&real, text.as_bytes())?;
    if let Some(permissions) = permissions {
        std::fs::set_permissions(&real, permissions)?;
    }
    read(root, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_only_what_was_read() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let made = write(root, "a.txt", "one\r\n", None).unwrap();
        assert!(write(root, "a.txt", "x", None).is_err());
        std::fs::write(root.join("a.txt"), "elsewhere").unwrap();
        assert!(write(root, "a.txt", "two", Some(&made.version)).is_err());
        let now = read(root, "a.txt").unwrap();
        write(root, "a.txt", "two", Some(&now.version)).unwrap();
        assert_eq!(read(root, "a.txt").unwrap().text, "two");
        std::fs::write(root.join("b.bin"), [0, 1, 255]).unwrap();
        assert!(read(root, "b.bin").is_err());
        assert_eq!(data(root, "b.bin").unwrap().0, "AAH/");
        assert_eq!(
            data(root, "a.txt").unwrap().1,
            read(root, "a.txt").unwrap().version
        );
        assert!(list(root, "").unwrap().iter().all(|f| f.modified > 0));
        let big = std::fs::File::create(root.join("big.png")).unwrap();
        big.set_len(MAX_DATA + 1).unwrap();
        assert!(data(root, "big.png").is_err());
    }

    #[test]
    fn finds_creates_moves_and_deletes() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for folder in ["app/Models", "node_modules/user", ".git"] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
        }
        std::fs::write(root.join("app/Models/User.php"), "x").unwrap();
        std::fs::write(root.join("node_modules/user/User.php"), "x").unwrap();
        let found = find(root, "user models").unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "app/Models/User.php");

        create_folder(root, "app/Http").unwrap();
        assert!(create_folder(root, "app/Http").is_err());
        rename(root, "app/Models/User.php", "app/Http/User.php").unwrap();
        std::fs::write(root.join("app/b.php"), "y").unwrap();
        assert!(rename(root, "app/b.php", "app/Http/User.php").is_err());
        assert!(delete(root, "app/Http").is_err());
        delete(root, "app/Http/User.php").unwrap();
        delete(root, "app/Http").unwrap();
        for path in ["", ".", "..", "../x", ".git", ".git/x", "app/.."] {
            assert!(delete(root, path).is_err(), "{path}");
            assert!(rename(root, path, "z").is_err(), "{path}");
        }
        #[cfg(unix)]
        {
            // The link goes, not what it leads to.
            let kept = tempfile::tempdir().unwrap();
            std::os::unix::fs::symlink(kept.path(), root.join("out")).unwrap();
            assert!(delete(root, "out/x").is_err());
            delete(root, "out").unwrap();
            assert!(kept.path().exists());
        }
    }

    #[test]
    fn paths_stay_in_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("site");
        std::fs::create_dir_all(root.join(".git/hooks")).unwrap();
        std::fs::write(dir.path().join("secret"), "s").unwrap();
        for path in [
            "../secret",
            "/etc/passwd",
            "a/../../secret",
            ".git/config",
            ".GIT/hooks/x",
        ] {
            assert!(resolve(&root, path).is_err(), "{path}");
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(dir.path(), root.join("out")).unwrap();
            std::os::unix::fs::symlink(dir.path().join("new"), root.join("dangling")).unwrap();
            assert!(read(&root, "out/secret").is_err());
            assert!(data(&root, "out/secret").is_err());
            assert!(write(&root, "out/new", "x", None).is_err());
            assert!(write(&root, "dangling", "x", None).is_err());
        }
        let names: Vec<_> = list(&root, "").unwrap();
        assert!(names.iter().all(|f| f.name != ".git"));
    }
}
