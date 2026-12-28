//! Reading and editing a site's text files, for the app on the phone (the
//! computer has editors). Paths never leave the site's folder, not even
//! through a symbolic link.

use std::path::{Component, Path, PathBuf};

use locdev_core::mobile::{SiteFile, SiteFileText};
use locdev_core::{AppError, ErrorCode};

use crate::fsutil::write_atomic;

const MAX_BYTES: u64 = 1024 * 1024;
const MAX_ENTRIES: usize = 2000;

fn version(bytes: &[u8]) -> String {
    super::mobile::hex(&super::mobile::sha256(bytes))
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
            })
        })
        .collect();
    files.sort_by_key(|f| (!f.dir, f.name.to_lowercase()));
    files.truncate(MAX_ENTRIES);
    Ok(files)
}

pub fn read(root: &Path, path: &str) -> Result<SiteFileText, AppError> {
    let real = resolve(root, path)?;
    let meta = std::fs::metadata(&real)?;
    if !meta.is_file() {
        return Err(AppError::invalid(format!("{path} isn't a file")));
    }
    if meta.len() > MAX_BYTES {
        return Err(AppError::invalid(format!("{path} is larger than 1 MB")));
    }
    let bytes = std::fs::read(&real)?;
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
            assert!(write(&root, "out/new", "x", None).is_err());
            assert!(write(&root, "dangling", "x", None).is_err());
        }
        let names: Vec<_> = list(&root, "").unwrap();
        assert!(names.iter().all(|f| f.name != ".git"));
    }
}
