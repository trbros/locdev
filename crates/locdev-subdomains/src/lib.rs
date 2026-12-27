//! Subdomain transport: gives apps that only route by path a route per
//! subdomain (`admin.shop.test/users` is the app's `/admin/users`), with code
//! that goes into the project and works the same in production.
//!
//! `plan` reads the project and says what would change; `apply` writes only
//! the plan the user reviewed. A file of the project is edited only when the
//! place is certain, and never replaced.

mod config;
mod edit;
mod frameworks;
mod library;

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use locdev_core::model::Stack;
use locdev_core::subdomains::{SubdomainTarget, Subdomains, matches};
use locdev_core::transport::{
    TransportConfig, TransportFile, TransportPlan, TransportState, TransportSupport,
};
use sha2::{Digest, Sha256};

pub struct Inputs<'a> {
    pub root: &'a Path,
    pub stack: &'a Stack,
    /// The site's rules in LocDev, which come before the app's.
    pub rules: &'a Subdomains,
}

const CONFIG: &str = "config.json";

fn same(a: &str, b: &str) -> bool {
    a.replace("\r\n", "\n") == b.replace("\r\n", "\n")
}

/// The project's own rules, wherever its framework keeps them.
fn project_config(root: &Path) -> Result<Option<TransportConfig>, String> {
    for folder in ["subdomains", "src/subdomains"] {
        let path = format!("{folder}/{CONFIG}");
        let Some(text) = frameworks::read(root, &path) else {
            continue;
        };
        // Another tool's folder isn't LocDev's to read.
        if !ours(root, folder) {
            continue;
        }
        return serde_json::from_str(&text)
            .map(Some)
            .map_err(|e| format!("{path} can't be read: {e}"));
    }
    Ok(None)
}

fn ours(root: &Path, folder: &str) -> bool {
    ["core.mjs", "__init__.py", "subdomains.php"]
        .iter()
        .any(|f| {
            frameworks::read(root, &format!("{folder}/{f}"))
                .is_some_and(|t| t.contains(library::MARKER))
        })
        || frameworks::read(root, &format!("{folder}/{CONFIG}"))
            .is_some_and(|t| t.contains("\"routes\""))
}

/// Folders of file-based routers named like a subdomain people use.
fn suggested(root: &Path) -> BTreeMap<String, String> {
    const ROUTES: [&str; 7] = [
        "app",
        "src/app",
        "pages",
        "src/pages",
        "app/pages",
        "src/routes",
        "server",
    ];
    const NAMES: [&str; 7] = [
        "admin",
        "api",
        "blog",
        "dashboard",
        "docs",
        "help",
        "status",
    ];
    let mut out = BTreeMap::new();
    for name in NAMES {
        if ROUTES.iter().any(|dir| root.join(dir).join(name).is_dir()) {
            out.insert(name.to_string(), format!("/{name}"));
        }
    }
    out
}

/// What LocDev's own rules do to the ones the app would answer.
fn shadowed(rules: &Subdomains, config: &TransportConfig) -> Vec<String> {
    let mut out = Vec::new();
    for pattern in config.routes.keys().filter(|p| !p.contains('*')) {
        match rules.rules.iter().find(|r| matches(&r.pattern, pattern)) {
            Some(rule) if rule.target != SubdomainTarget::Site => out.push(format!(
                "Here, `{pattern}` goes where LocDev's own rule for `{}` sends it, and the app never sees it.",
                rule.pattern
            )),
            None if !rules.wildcard => out.push(format!(
                "The site's wildcard is off and `{pattern}` isn't listed, so LocDev doesn't send it to the app."
            )),
            _ => {}
        }
    }
    out
}

fn file(path: String, before: Option<&str>, content: String, library: bool) -> TransportFile {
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

fn hash(files: &[TransportFile]) -> String {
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

/// What the site has and what `apply` would write, for `wanted` or the
/// project's own rules.
pub fn plan(inputs: &Inputs, wanted: Option<&TransportConfig>) -> Result<TransportPlan, String> {
    let wiring = frameworks::wiring(inputs);
    let support = wiring.support.unwrap_or(TransportSupport::Automatic);
    let saved = project_config(inputs.root)?;
    let mut config = match wanted.or(saved.as_ref()) {
        Some(config) => config::check(config)?,
        None => TransportConfig::default(),
    };
    config.trailing_slash |= wiring.trailing_slash;

    let mut files = Vec::new();
    let mut missing = false;
    if !wiring.library.is_empty() && !config.routes.is_empty() {
        let folder = wiring.folder;
        let typescript = inputs.root.join("tsconfig.json").exists();
        let mut add = |name: &str, after: &str, library: bool| {
            let path = format!("{folder}/{name}");
            let before = frameworks::read(inputs.root, &path);
            missing |= library && before.is_none();
            if before.as_deref().is_none_or(|b| !same(b, after)) {
                files.push(file(path, before.as_deref(), after.into(), library));
            }
        };
        for (name, text) in wiring.library.iter().copied().flatten() {
            if typescript || !name.ends_with(".d.mts") {
                add(name, text, true);
            }
        }
        // Compared by meaning: the user may format it another way.
        if saved.as_ref() != Some(&config) {
            add(CONFIG, &config::text(&config), false);
        }
        if files.iter().any(|f| f.diff.is_some()) && !ours(inputs.root, folder) {
            return Err(format!(
                "the project already has a `{folder}` folder that isn't LocDev's; LocDev doesn't overwrite it"
            ));
        }
        // Last, so the project never calls code that isn't there yet.
        files.extend(
            wiring
                .edits
                .into_iter()
                .map(|(path, before, after)| file(path, before.as_deref(), after, false)),
        );
    }

    let has_rules = saved.as_ref().is_some_and(|c| !c.routes.is_empty());
    let state = match support {
        TransportSupport::Automatic if has_rules && wiring.connected && !missing => {
            TransportState::Ready
        }
        TransportSupport::Manual if has_rules && !missing && !wiring.library.is_empty() => {
            TransportState::Ready
        }
        _ if saved.is_some() || wiring.connected => TransportState::Partial,
        _ => TransportState::None,
    };
    let mut warnings: Vec<String> = Vec::new();
    if !config.routes.is_empty() {
        warnings.extend(shadowed(inputs.rules, &config));
        if config.domains.is_empty() && !wiring.library.is_empty() {
            warnings.push("No production domain yet: the subdomains work on this computer, and once deployed only the main site answers.".into());
        }
        warnings.extend(wiring.warnings.iter().map(|w| w.to_string()));
    }
    Ok(TransportPlan {
        framework: inputs.stack.framework.clone(),
        support,
        state,
        note: wiring.note.map(Into::into),
        docs: wiring.docs.map(Into::into),
        suggested: suggested(inputs.root),
        hash: hash(&files),
        files,
        steps: wiring.steps,
        warnings,
        config,
    })
}

fn write(root: &Path, file: &TransportFile) -> Result<(), String> {
    let path = root.join(&file.path);
    let error = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::AlreadyExists => {
            format!("{} already exists; LocDev doesn't overwrite it", file.path)
        }
        _ => format!("{}: {e}", file.path),
    };
    let dir = path.parent().unwrap_or(root);
    std::fs::create_dir_all(dir).map_err(error)?;
    // The project's folder, not one a link points to.
    let inside = dir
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

/// Writes the plan the user reviewed (`expected` is its hash) and returns
/// what the project has afterwards.
pub fn apply(
    inputs: &Inputs,
    wanted: &TransportConfig,
    expected: &str,
) -> Result<TransportPlan, String> {
    let plan = plan(inputs, Some(wanted))?;
    if plan.config.routes.is_empty() {
        return Err("add at least one subdomain".into());
    }
    if plan.hash != expected {
        return Err("the project changed since you reviewed the files; review it again".into());
    }
    for file in &plan.files {
        write(inputs.root, file)?;
    }
    self::plan(inputs, None)
}

/// For the deploy checks: `None` when the project has no transport.
pub fn status(root: &Path, stack: &Stack) -> Option<Result<TransportPlan, String>> {
    let rules = Subdomains::default();
    let found = project_config(root).transpose()?;
    Some(found.and_then(|_| {
        plan(
            &Inputs {
                root,
                stack,
                rules: &rules,
            },
            None,
        )
    }))
}

#[cfg(test)]
mod tests;
