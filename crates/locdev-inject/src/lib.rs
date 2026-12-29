//! Code LocDev adds to a project: the plan the user reviews, its hash, and
//! writing exactly that and nothing else.

use std::io::Write;
use std::path::Path;

use locdev_core::transport::TransportFile;
use sha2::{Digest, Sha256};

/// Equal but for the line breaks Git may have changed.
pub fn same(a: &str, b: &str) -> bool {
    a.replace("\r\n", "\n") == b.replace("\r\n", "\n")
}

pub fn file(path: String, before: Option<&str>, content: String, library: bool) -> TransportFile {
    let diff = before.map(|before| {
        similar::TextDiff::from_lines(before, &content)
            .unified_diff()
            .context_radius(3)
            .to_string()
    });
    TransportFile {
        path,
        content,
        diff,
        library,
    }
}

/// Of everything `write` would do.
pub fn hash(files: &[TransportFile]) -> String {
    let mut hasher = Sha256::new();
    for file in files {
        let diff = file.diff.as_deref().unwrap_or("new");
        for part in [file.path.as_str(), diff, file.content.as_str()] {
            hasher.update((part.len() as u64).to_le_bytes());
            hasher.update(part.as_bytes());
        }
    }
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn write_one(root: &Path, file: &TransportFile) -> Result<(), String> {
    let path = root.join(&file.path);
    let error = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::AlreadyExists => {
            format!("{} already exists; LocDev doesn't overwrite it", file.path)
        }
        _ => format!("{}: {e}", file.path),
    };
    let dir = path.parent().unwrap_or(root);
    std::fs::create_dir_all(dir).map_err(error)?;
    // The project's folder, not one a link points to. An edit follows the
    // file's own link too; a new file never opens one.
    let target = if file.diff.is_some() { &path } else { dir };
    let inside = target
        .canonicalize()
        .and_then(|d| Ok(d.starts_with(root.canonicalize()?)));
    if !inside.map_err(error)? {
        return Err(format!("{} is outside the project", file.path));
    }
    let mut options = std::fs::OpenOptions::new();
    options.write(true);
    match file.diff {
        Some(_) => options.truncate(true),
        None => options.create_new(true),
    };
    let mut out = options.open(&path).map_err(error)?;
    out.write_all(file.content.as_bytes())
        .and_then(|_| out.sync_all())
        .map_err(error)
}

/// Writes the reviewed files in order: a new one never replaces a file that
/// appeared meanwhile, and none lands outside the project.
pub fn write(root: &Path, files: &[TransportFile]) -> Result<(), String> {
    files.iter().try_for_each(|file| write_one(root, file))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_replaces_or_escapes() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("app");
        std::fs::create_dir(&root).unwrap();
        let new = file("a/b.txt".into(), None, "one\n".into(), false);
        write(&root, std::slice::from_ref(&new)).unwrap();
        assert!(write(&root, &[new]).unwrap_err().contains("already exists"));
        let edit = file("a/b.txt".into(), Some("one\n"), "two\n".into(), false);
        assert!(edit.diff.as_deref().unwrap().contains("+two"));
        write(&root, &[edit]).unwrap();
        assert_eq!(
            std::fs::read_to_string(root.join("a/b.txt")).unwrap(),
            "two\n"
        );
        let out = file("../x.txt".into(), None, "x".into(), false);
        assert!(write(&root, &[out]).unwrap_err().contains("outside"));
        assert!(!dir.path().join("x.txt").exists());
    }

    #[cfg(unix)]
    #[test]
    fn an_edit_never_follows_a_link_out() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("app");
        std::fs::create_dir(&root).unwrap();
        let shared = dir.path().join("shared.json");
        std::fs::write(&shared, "one\n").unwrap();
        std::os::unix::fs::symlink(&shared, root.join("config.json")).unwrap();
        let edit = file("config.json".into(), Some("one\n"), "two\n".into(), false);
        assert!(write(&root, &[edit]).unwrap_err().contains("outside"));
        assert_eq!(std::fs::read_to_string(&shared).unwrap(), "one\n");
    }
}
