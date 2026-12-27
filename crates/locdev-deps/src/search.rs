//! Search and the facts each official registry publishes about a package.
//! "Good" is only what the registry itself proves (where it was built, a
//! reserved name); the rest is shown for the user to judge.

use locdev_core::deps::Advisory;
use locdev_core::packages::{
    Downloads, PackageCheck, PackageHit, Period, Registry, Signal, SignalLevel,
};
use serde_json::Value;

use crate::add::{Exact, valid_name, valid_version};
use crate::registry::{FetchError, advisories_for, get_json, repo_url, urlencode};

const JSON: &str = "application/json";
const LIMIT: usize = 20;
/// Younger than this is worth a second look.
const NEW_DAYS: u64 = 30;

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().trim().to_string()
}

fn some(v: &Value) -> Option<String> {
    Some(text(v)).filter(|t| !t.is_empty())
}

fn repo(v: &Value) -> Option<String> {
    repo_url(v.as_str()?)
}

fn count(v: &Value, period: Period) -> Option<Downloads> {
    v.as_u64().map(|count| Downloads { count, period })
}

pub fn page(registry: Registry, name: &str) -> String {
    match registry {
        Registry::Npm => format!("https://www.npmjs.com/package/{name}"),
        Registry::Packagist => format!("https://packagist.org/packages/{name}"),
        Registry::Pypi => format!("https://pypi.org/project/{name}/"),
        Registry::Rubygems => format!("https://rubygems.org/gems/{name}"),
        Registry::Crates => format!("https://crates.io/crates/{name}"),
        Registry::Nuget => format!("https://www.nuget.org/packages/{name}"),
        Registry::Go => format!("https://pkg.go.dev/{name}"),
    }
}

fn hit(registry: Registry, name: String) -> PackageHit {
    PackageHit {
        page: page(registry, &name),
        name,
        ..Default::default()
    }
}

/// Descriptions are plain text here; npm's are often a README's badges.
fn plain(text: &str) -> String {
    let text = text.trim();
    let text = if text.starts_with("[![") || text.starts_with("<") {
        ""
    } else {
        text
    };
    text.lines()
        .next()
        .unwrap_or("")
        .chars()
        .take(200)
        .collect()
}

pub fn search(registry: Registry, query: &str) -> Result<Vec<PackageHit>, FetchError> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    if !registry.searchable() {
        return match check(registry, query, None) {
            Ok(found) => Ok(vec![PackageHit {
                version: found.version,
                description: found.description,
                repository: found.repository,
                ..hit(registry, found.name)
            }]),
            Err(FetchError::NotFound | FetchError::Invalid(_)) => Ok(Vec::new()),
            Err(e) => Err(e),
        };
    }
    let q = urlencode(query);
    let list = |url: String, key: &str| -> Result<Vec<Value>, FetchError> {
        let mut doc = get_json(&url, JSON)?;
        let found = if key.is_empty() {
            doc.take()
        } else {
            doc[key].take()
        };
        Ok(match found {
            Value::Array(items) => items,
            _ => Vec::new(),
        })
    };
    let hits = match registry {
        Registry::Npm => list(
            format!("https://registry.npmjs.org/-/v1/search?text={q}&size={LIMIT}"),
            "objects",
        )?
        .iter()
        .map(|o| {
            let p = &o["package"];
            PackageHit {
                version: text(&p["version"]),
                description: plain(&text(&p["description"])),
                downloads: count(&o["downloads"]["weekly"], Period::Week),
                repository: repo(&p["links"]["repository"]),
                ..hit(registry, text(&p["name"]))
            }
        })
        .collect(),
        Registry::Packagist => list(
            format!("https://packagist.org/search.json?q={q}&per_page={LIMIT}"),
            "results",
        )?
        .iter()
        .map(|p| PackageHit {
            description: plain(&text(&p["description"])),
            downloads: count(&p["downloads"], Period::Total),
            repository: repo(&p["repository"]),
            ..hit(registry, text(&p["name"]))
        })
        .collect(),
        Registry::Rubygems => list(
            format!("https://rubygems.org/api/v1/search.json?query={q}"),
            "",
        )?
        .iter()
        .map(|p| PackageHit {
            version: text(&p["version"]),
            description: plain(&text(&p["info"])),
            downloads: count(&p["downloads"], Period::Total),
            repository: repo(&p["source_code_uri"]).or_else(|| repo(&p["homepage_uri"])),
            ..hit(registry, text(&p["name"]))
        })
        .collect(),
        Registry::Crates => list(
            format!("https://crates.io/api/v1/crates?q={q}&per_page={LIMIT}"),
            "crates",
        )?
        .iter()
        .map(|p| PackageHit {
            version: some(&p["max_stable_version"]).unwrap_or_else(|| text(&p["max_version"])),
            description: plain(&text(&p["description"])),
            downloads: count(&p["recent_downloads"], Period::Quarter),
            repository: repo(&p["repository"]),
            ..hit(registry, text(&p["name"]))
        })
        .collect(),
        Registry::Nuget => list(
            format!(
                "https://azuresearch-usnc.nuget.org/query?q={q}&take={LIMIT}&semVerLevel=2.0.0"
            ),
            "data",
        )?
        .iter()
        .map(|p| PackageHit {
            version: text(&p["version"]),
            description: plain(&text(&p["description"])),
            downloads: count(&p["totalDownloads"], Period::Total),
            repository: repo(&p["projectUrl"]),
            ..hit(registry, text(&p["id"]))
        })
        .collect(),
        Registry::Pypi | Registry::Go => Vec::new(),
    };
    // A name LocDev wouldn't install isn't worth offering.
    let mut hits: Vec<PackageHit> = hits;
    hits.retain(|h| valid_name(registry, &h.name));
    hits.truncate(LIMIT);
    Ok(hits)
}

struct Facts {
    version: String,
    description: String,
    repository: Option<String>,
    license: Option<String>,
    signals: Vec<Signal>,
    /// When the package first appeared (`2024-01-31…`).
    created: Option<String>,
}

fn signal(level: SignalLevel, text: impl Into<String>) -> Signal {
    Signal {
        level,
        text: text.into(),
    }
}

/// Days from `2024-01-31T…` to `now` (Unix ms).
fn age(date: &str, now: u64) -> Option<u64> {
    let mut parts = date.get(..10)?.split('-').map(|p| p.parse::<i64>().ok());
    let (y, m, d) = (parts.next()??, parts.next()??, parts.next()??);
    let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let days = y * 365 + y / 4 - y / 100 + y / 400 + (153 * m + 2) / 5 + d - 1 - 719_468;
    u64::try_from((now / 86_400_000) as i64 - days).ok()
}

/// Everything known about a package at one version (the newest stable one
/// by default), including its known vulnerabilities.
pub fn check(
    registry: Registry,
    name: &str,
    version: Option<&str>,
) -> Result<PackageCheck, FetchError> {
    if !valid_name(registry, name) || version.is_some_and(|v| !valid_version(v)) {
        return Err(FetchError::Invalid(format!(
            "'{name}' is not a {} package name",
            registry.label()
        )));
    }
    let facts = match registry {
        Registry::Npm => npm(name, version)?,
        Registry::Packagist => packagist(name, version)?,
        Registry::Pypi => pypi(name, version)?,
        Registry::Rubygems => rubygems(name, version)?,
        Registry::Crates => crates(name, version)?,
        Registry::Nuget => nuget(name, version)?,
        Registry::Go => go(name, version)?,
    };
    if !valid_version(&facts.version) {
        return Err(FetchError::NotFound);
    }
    let mut signals = facts.signals;
    if let Some(days) = facts
        .created
        .as_deref()
        .and_then(|c| age(c, locdev_core::model::now_ms()))
        && days < NEW_DAYS
    {
        signals.push(signal(
            SignalLevel::Warning,
            format!("The package is {days} days old. Check that the name is the one you want."),
        ));
    }
    if facts.repository.is_none() {
        signals.push(signal(
            SignalLevel::Warning,
            "It doesn't say where its source code is.",
        ));
    }
    let exact = Exact {
        name: name.to_string(),
        version: facts.version.clone(),
        pinned: true,
    };
    let found = advisories_for(osv(registry), std::slice::from_ref(&exact))?;
    let advisories: Vec<Advisory> = found.into_iter().flatten().collect();
    if advisories.iter().any(|a| a.id.starts_with("MAL-")) {
        signals.insert(
            0,
            signal(
                SignalLevel::Blocked,
                "Reported as malware. LocDev doesn't install it.",
            ),
        );
    }
    Ok(PackageCheck {
        page: page(registry, name),
        name: exact.name,
        version: exact.version,
        exact: false,
        description: plain(&facts.description),
        repository: facts.repository,
        license: facts.license,
        signals,
        advisories,
    })
}

/// The registry's name in osv.dev.
fn osv(registry: Registry) -> &'static str {
    match registry {
        Registry::Npm => "npm",
        Registry::Packagist => "Packagist",
        Registry::Pypi => "PyPI",
        Registry::Rubygems => "RubyGems",
        Registry::Crates => "crates.io",
        Registry::Nuget => "NuGet",
        Registry::Go => "Go",
    }
}

const PROVENANCE: &str =
    "Built and published by its public CI, with a signed record (provenance) in the registry.";

fn npm(name: &str, version: Option<&str>) -> Result<Facts, FetchError> {
    let at = version.unwrap_or("latest");
    let path = name.replace('/', "%2f");
    let doc = get_json(&format!("https://registry.npmjs.org/{path}/{at}"), JSON)?;
    let mut signals = Vec::new();
    if !doc["dist"]["attestations"]["provenance"].is_null() {
        signals.push(signal(SignalLevel::Good, PROVENANCE));
    }
    if let Some(why) = some(&doc["deprecated"]) {
        signals.push(signal(SignalLevel::Warning, format!("Deprecated: {why}")));
    }
    let scripts = ["preinstall", "install", "postinstall"];
    if scripts.iter().any(|s| doc["scripts"][s].is_string()) {
        signals.push(signal(
            SignalLevel::Info,
            "It has an install script, which only runs if you allow it.",
        ));
    }
    let url = format!("https://api.npmjs.org/downloads/point/last-week/{name}");
    // Nice to have: the package is installable without it.
    if let Ok(doc) = get_json(&url, JSON)
        && doc["downloads"].as_u64().is_some_and(|n| n < 500)
    {
        signals.push(signal(
            SignalLevel::Warning,
            format!(
                "Few people use it: {} downloads last week.",
                doc["downloads"]
            ),
        ));
    }
    let search = format!("https://registry.npmjs.org/{path}");
    // The full document has the dates, and is heavy: only for names nobody knows.
    let created = signals
        .iter()
        .any(|s| s.text.starts_with("Few people"))
        .then(|| get_json(&search, JSON).ok())
        .flatten()
        .and_then(|d| some(&d["time"]["created"]));
    Ok(Facts {
        version: text(&doc["version"]),
        description: text(&doc["description"]),
        repository: repo(&doc["repository"]["url"]).or_else(|| repo(&doc["repository"])),
        license: some(&doc["license"]),
        signals,
        created,
    })
}

fn packagist(name: &str, version: Option<&str>) -> Result<Facts, FetchError> {
    let doc = get_json(&format!("https://packagist.org/packages/{name}.json"), JSON)?;
    let p = &doc["package"];
    let empty = serde_json::Map::new();
    let versions = p["versions"].as_object().unwrap_or(&empty);
    let chosen = match version {
        Some(v) => versions
            .keys()
            .find(|k| k.trim_start_matches('v') == v.trim_start_matches('v')),
        None => versions
            .keys()
            .filter_map(|k| {
                let parsed = locdev_core::semver::Version::parse_composer(k)?;
                (parsed.pre.is_empty() && !k.contains("dev")).then_some((parsed, k))
            })
            .max_by(|a, b| a.0.cmp(&b.0))
            .map(|(_, k)| k),
    }
    .ok_or(FetchError::NotFound)?;
    let mut signals = vec![signal(
        SignalLevel::Info,
        "Packagist installs from the repository above; it doesn't verify who publishes.",
    )];
    match &p["abandoned"] {
        Value::String(other) => signals.push(signal(
            SignalLevel::Warning,
            format!("Abandoned by its author, who suggests {other}."),
        )),
        Value::Bool(true) => signals.push(signal(SignalLevel::Warning, "Abandoned by its author.")),
        _ => {}
    }
    if let Some(total) = p["downloads"]["monthly"].as_u64().filter(|n| *n < 500) {
        signals.push(signal(
            SignalLevel::Warning,
            format!("Few people use it: {total} installs last month."),
        ));
    }
    Ok(Facts {
        version: chosen.trim_start_matches('v').to_string(),
        description: text(&p["description"]),
        repository: repo(&p["repository"]),
        license: some(&versions[chosen]["license"][0]),
        signals,
        created: some(&p["time"]),
    })
}

fn pypi(name: &str, version: Option<&str>) -> Result<Facts, FetchError> {
    let at = version.map(|v| format!("/{v}")).unwrap_or_default();
    let doc = get_json(&format!("https://pypi.org/pypi/{name}{at}/json"), JSON)?;
    let info = &doc["info"];
    let version = text(&info["version"]);
    let mut signals = Vec::new();
    let index = get_json(
        &format!("https://pypi.org/simple/{}/", crate::add::normal(name)),
        "application/vnd.pypi.simple.v1+json",
    )?;
    let files: Vec<&Value> = doc["urls"].as_array().into_iter().flatten().collect();
    let listed: Vec<&Value> = index["files"].as_array().into_iter().flatten().collect();
    let proven = |file: &&Value| {
        listed
            .iter()
            .any(|f| f["filename"] == file["filename"] && f["provenance"].is_string())
    };
    if !files.is_empty() && files.iter().all(proven) {
        signals.push(signal(SignalLevel::Good, PROVENANCE));
    }
    if info["yanked"].as_bool() == Some(true) {
        signals.push(signal(
            SignalLevel::Warning,
            "Its author withdrew this version.",
        ));
    }
    if !files.iter().any(|f| f["packagetype"] == "bdist_wheel") {
        signals.push(signal(
            SignalLevel::Info,
            "It has no wheel: installing runs its build code, which only happens if you allow it.",
        ));
    }
    let urls = info["project_urls"].as_object();
    let repository = urls
        .into_iter()
        .flatten()
        .filter_map(|(_, u)| repo(u))
        .find(|u| {
            u.contains("github.com") || u.contains("gitlab.com") || u.contains("codeberg.org")
        })
        .or_else(|| repo(&info["home_page"]));
    let created = listed
        .iter()
        .filter_map(|f| f["upload-time"].as_str())
        .min()
        .map(Into::into);
    Ok(Facts {
        version,
        description: text(&info["summary"]),
        repository,
        license: some(&info["license_expression"])
            .or_else(|| some(&info["license"]).filter(|l| l.len() < 60)),
        signals,
        created,
    })
}

fn rubygems(name: &str, version: Option<&str>) -> Result<Facts, FetchError> {
    let doc = get_json(
        &format!("https://rubygems.org/api/v1/versions/{name}.json"),
        JSON,
    )?;
    let all: Vec<&Value> = doc.as_array().into_iter().flatten().collect();
    let found = match version {
        Some(v) => all.iter().find(|x| x["number"] == v),
        None => all.iter().find(|x| x["prerelease"] == false),
    }
    .ok_or(FetchError::NotFound)?;
    let number = text(&found["number"]);
    let mut signals = Vec::new();
    let url = format!("https://rubygems.org/api/v1/attestations/{name}-{number}.json");
    if get_json(&url, JSON).is_ok_and(|a| a.as_array().is_some_and(|a| !a.is_empty())) {
        signals.push(signal(SignalLevel::Good, PROVENANCE));
    }
    if found["metadata"]["rubygems_mfa_required"] == "true" {
        signals.push(signal(
            SignalLevel::Info,
            "Its authors need two-factor sign-in to publish.",
        ));
    }
    let meta = &found["metadata"];
    let repository = ["source_code_uri", "homepage_uri"]
        .iter()
        .find_map(|k| repo(&meta[k]))
        .or_else(|| {
            let gem = get_json(
                &format!("https://rubygems.org/api/v1/gems/{name}.json"),
                JSON,
            )
            .ok()?;
            repo(&gem["source_code_uri"]).or_else(|| repo(&gem["homepage_uri"]))
        });
    Ok(Facts {
        version: number,
        description: text(&found["summary"]),
        repository,
        license: some(&found["licenses"][0]),
        signals,
        created: all.last().and_then(|v| some(&v["created_at"])),
    })
}

fn crates(name: &str, version: Option<&str>) -> Result<Facts, FetchError> {
    let doc = get_json(&format!("https://crates.io/api/v1/crates/{name}"), JSON)?;
    let c = &doc["crate"];
    let at = version.map(Into::into).unwrap_or_else(|| {
        some(&c["max_stable_version"]).unwrap_or_else(|| text(&c["max_version"]))
    });
    let v = doc["versions"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|v| v["num"] == at.as_str())
        .ok_or(FetchError::NotFound)?;
    let mut signals = Vec::new();
    if !v["trustpub_data"].is_null() {
        signals.push(signal(
            SignalLevel::Good,
            "Published straight from its repository's CI (trusted publishing).",
        ));
    }
    if v["yanked"] == true {
        signals.push(signal(
            SignalLevel::Warning,
            "Its author withdrew this version.",
        ));
    }
    if let Some(n) = c["recent_downloads"].as_u64().filter(|n| *n < 1000) {
        signals.push(signal(
            SignalLevel::Warning,
            format!("Few people use it: {n} downloads in 90 days."),
        ));
    }
    Ok(Facts {
        version: at,
        description: text(&c["description"]),
        repository: repo(&c["repository"]),
        license: some(&v["license"]),
        signals,
        created: some(&c["created_at"]),
    })
}

fn nuget(name: &str, version: Option<&str>) -> Result<Facts, FetchError> {
    let url = format!(
        "https://azuresearch-usnc.nuget.org/query?q=packageid:{}&take=1&semVerLevel=2.0.0",
        urlencode(name)
    );
    let doc = get_json(&url, JSON)?;
    let p = &doc["data"][0];
    if !text(&p["id"]).eq_ignore_ascii_case(name) {
        return Err(FetchError::NotFound);
    }
    let versions = p["versions"].as_array();
    let at = match version {
        Some(v) => versions
            .into_iter()
            .flatten()
            .find(|x| x["version"] == v)
            .map(|x| text(&x["version"]))
            .ok_or(FetchError::NotFound)?,
        None => text(&p["version"]),
    };
    let mut signals = Vec::new();
    if p["verified"] == true {
        let owner = text(&p["owners"][0]);
        signals.push(signal(
            SignalLevel::Good,
            format!("NuGet reserved this name for its owner ({owner})."),
        ));
    }
    if let Some(n) = p["totalDownloads"].as_u64().filter(|n| *n < 1000) {
        signals.push(signal(
            SignalLevel::Warning,
            format!("Few people use it: {n} downloads in total."),
        ));
    }
    Ok(Facts {
        version: at,
        description: text(&p["description"]),
        repository: repo(&p["projectUrl"]),
        license: None,
        signals,
        created: None,
    })
}

fn go(name: &str, version: Option<&str>) -> Result<Facts, FetchError> {
    // The proxy writes capitals as `!x`.
    let path: String = name
        .chars()
        .map(|c| match c.is_ascii_uppercase() {
            true => format!("!{}", c.to_ascii_lowercase()),
            false => c.to_string(),
        })
        .collect();
    let url = match version {
        Some(v) => format!("https://proxy.golang.org/{path}/@v/{v}.info"),
        None => format!("https://proxy.golang.org/{path}/@latest"),
    };
    let doc = get_json(&url, JSON)?;
    let host = name.split('/').take(3).collect::<Vec<_>>().join("/");
    let repository = repo(&doc["Origin"]["URL"]).or_else(|| {
        host.starts_with("github.com/")
            .then(|| format!("https://{host}"))
    });
    Ok(Facts {
        version: text(&doc["Version"]),
        description: String::new(),
        repository,
        license: None,
        signals: vec![signal(
            SignalLevel::Good,
            "The name is the address of its source, and Go checks the download against a public log (sum.golang.org).",
        )],
        created: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ages() {
        let now = 1_798_329_600_000; // 2026-12-27
        assert_eq!(age("2026-12-27T01:00:00Z", now), Some(0));
        assert_eq!(age("2026-11-27", now), Some(30));
        assert_eq!(age("2024-02-29", now), Some(1032));
        assert_eq!(age("nope", now), None);
    }

    /// The real registries: `cargo test -p locdev-deps -- --ignored`.
    #[test]
    #[ignore = "needs the network"]
    fn the_registries_answer() {
        for (registry, query, name) in [
            (Registry::Npm, "aws sdk s3", "@aws-sdk/client-s3"),
            (
                Registry::Packagist,
                "flysystem s3",
                "league/flysystem-aws-s3-v3",
            ),
            (Registry::Pypi, "boto3", "boto3"),
            (Registry::Rubygems, "aws-sdk-s3", "aws-sdk-s3"),
            (Registry::Crates, "aws-sdk-s3", "aws-sdk-s3"),
            (Registry::Nuget, "AWSSDK.S3", "AWSSDK.S3"),
            (
                Registry::Go,
                "github.com/aws/aws-sdk-go-v2/service/s3",
                "github.com/aws/aws-sdk-go-v2/service/s3",
            ),
        ] {
            let hits = search(registry, query).unwrap();
            assert!(hits.iter().any(|h| h.name == name), "{registry:?} {hits:?}");
            let found = check(registry, name, None).unwrap();
            println!("{registry:?} {found:#?}");
            assert!(found.repository.is_some(), "{found:?}");
        }
        let old = check(Registry::Pypi, "requests", Some("2.19.0")).unwrap();
        assert!(!old.advisories.is_empty());
        assert!(matches!(
            check(Registry::Npm, "this-is-not-a-package-locdev", None),
            Err(FetchError::NotFound)
        ));
    }
}
