//! Other local environments on this computer (Laragon, Herd, Valet, XAMPP…):
//! where their sites are, so that `doctor` can say how to serve them with
//! LocDev too, and who may be holding port 80. Read only.

use std::path::{Path, PathBuf};

use locdev_core::model::{Check, CheckLevel};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OtherTool {
    pub name: &'static str,
    /// The folders it serves that exist and have projects in them.
    pub sites: Vec<PathBuf>,
}

/// Folders where a tool may live, and the one its sites are in by default.
struct Known {
    name: &'static str,
    /// Any of these exists: the tool is (or was) installed.
    signs: Vec<PathBuf>,
    sites: PathBuf,
    /// Valet's `config.json` (Herd has one too): the folders it parks.
    config: Option<PathBuf>,
}

fn known(home: &Path) -> Vec<Known> {
    let folder = |name, root: &str, sites: &str| Known {
        name,
        signs: vec![root.into()],
        sites: Path::new(root).join(sites),
        config: None,
    };
    let mut all = Vec::new();
    if cfg!(windows) {
        let herd = home.join(".config").join("herd");
        all.push(folder("Laragon", r"C:\laragon", "www"));
        all.push(Known {
            name: "Herd",
            config: Some(herd.join("config").join("valet").join("config.json")),
            signs: vec![herd],
            sites: home.join("Herd"),
        });
        all.push(folder("XAMPP", r"C:\xampp", "htdocs"));
        all.push(folder("WampServer", r"C:\wamp64", "www"));
        all.push(folder("MAMP", r"C:\MAMP", "htdocs"));
        return all;
    }
    if cfg!(target_os = "macos") {
        let herd = home.join("Library/Application Support/Herd");
        all.push(Known {
            name: "Herd",
            config: Some(herd.join("config/valet/config.json")),
            signs: vec![herd],
            sites: home.join("Herd"),
        });
        all.push(folder("MAMP", "/Applications/MAMP", "htdocs"));
        all.push(folder("XAMPP", "/Applications/XAMPP", "htdocs"));
    } else {
        all.push(folder("XAMPP", "/opt/lampp", "htdocs"));
    }
    // Valet on Linux (the community port) kept the older folder.
    for dir in [".config/valet", ".valet"] {
        all.push(Known {
            name: "Valet",
            config: Some(home.join(dir).join("config.json")),
            signs: vec![home.join(dir).join("config.json")],
            sites: home.join(dir).join("Sites"),
        });
    }
    all
}

pub fn find(home: &Path) -> Vec<OtherTool> {
    known(home).into_iter().filter_map(look).collect()
}

fn look(tool: Known) -> Option<OtherTool> {
    if !tool.signs.iter().any(|sign| sign.exists()) {
        return None;
    }
    let mut sites = tool
        .config
        .and_then(|file| std::fs::read(file).ok())
        .map(|raw| parked(&raw))
        .unwrap_or_default();
    if !sites.contains(&tool.sites) {
        sites.push(tool.sites);
    }
    sites.retain(|dir| projects(dir) > 0);
    Some(OtherTool {
        name: tool.name,
        sites,
    })
}

/// `paths` of Valet's `config.json`.
fn parked(raw: &[u8]) -> Vec<PathBuf> {
    let Ok(config) = serde_json::from_slice::<serde_json::Value>(raw) else {
        return Vec::new();
    };
    let paths = config["paths"].as_array().into_iter().flatten();
    paths
        .filter_map(|p| Some(PathBuf::from(p.as_str()?)))
        .filter(|p| p.is_absolute())
        .collect()
}

/// Folders right below `dir`, hidden ones left out.
fn projects(dir: &Path) -> usize {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    entries
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.') && e.path().is_dir())
        .count()
}

/// One note per folder that LocDev doesn't serve yet.
pub fn checks(tools: &[OtherTool], served: impl Fn(&Path) -> bool) -> Vec<Check> {
    let mut checks: Vec<Check> = Vec::new();
    for tool in tools {
        for dir in tool.sites.iter().filter(|dir| !served(dir)) {
            if checks.iter().any(|c| c.folder.as_ref() == Some(dir)) {
                continue;
            }
            let count = projects(dir);
            let mut check = Check::new(
                &format!("import-{}-{}", tool.name.to_lowercase(), checks.len()),
                &format!("Sites from {}", tool.name),
                CheckLevel::Info,
                format!(
                    "{count} folder{} in {}; LocDev can serve them where they are, without changing the files",
                    if count == 1 { "" } else { "s" },
                    dir.display()
                ),
            )
            .with_remedy(format!("locdev park {}", quoted(dir)));
            check.folder = Some(dir.clone());
            checks.push(check);
        }
    }
    checks
}

/// For a command the user copies: PowerShell, cmd and sh all take double
/// quotes.
pub fn quoted(path: &Path) -> String {
    let text = path.display().to_string();
    match text.contains([' ', '\\', '(', '&', '\'']) {
        true => format!("\"{text}\""),
        false => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_folders_a_tool_serves() {
        let home = tempfile::tempdir().unwrap();
        let (code, sites) = (home.path().join("code"), home.path().join("Sites"));
        for dir in [code.join("shop"), code.join(".cache"), sites.clone()] {
            std::fs::create_dir_all(dir).unwrap();
        }
        let config = home.path().join("config.json");
        let paths = serde_json::json!({ "tld": "test", "paths": [code, "relative"] });
        std::fs::write(&config, paths.to_string()).unwrap();
        let tool = |sign: &Path| Known {
            name: "Valet",
            signs: vec![sign.to_path_buf()],
            sites: sites.clone(),
            config: Some(config.clone()),
        };

        // `Sites` is empty: nothing to serve there.
        let found = look(tool(&config)).unwrap();
        assert_eq!(found.sites, std::slice::from_ref(&code));
        assert_eq!(look(tool(&home.path().join("missing"))), None);

        let notes = checks(std::slice::from_ref(&found), |_| false);
        assert_eq!(notes.len(), 1);
        assert!(notes[0].detail.starts_with("1 folder in "));
        assert_eq!(notes[0].folder.as_ref(), Some(&code));
        assert!(checks(&[found], |dir| dir == code).is_empty());
    }

    #[test]
    fn survives_a_broken_config() {
        assert!(parked(b"not json").is_empty());
        assert!(parked(br#"{"paths":"x"}"#).is_empty());
    }

    #[test]
    fn quotes_paths_for_a_shell() {
        assert_eq!(quoted(Path::new("/home/ana/code")), "/home/ana/code");
        assert_eq!(quoted(Path::new(r"C:\laragon\www")), r#""C:\laragon\www""#);
        assert_eq!(
            quoted(Path::new("/Users/ana/My Sites")),
            "\"/Users/ana/My Sites\""
        );
    }
}
