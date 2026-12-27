//! `config.json`: checked before it reaches a project.

use std::collections::BTreeMap;

use locdev_core::subdomains::normalize;
use locdev_core::transport::TransportConfig;

fn domain(value: &str) -> Result<String, String> {
    let name = value.trim().to_ascii_lowercase();
    let name = name
        .split_once("://")
        .map_or(name.as_str(), |(_, rest)| rest);
    let name = name.split(['/', ':']).next().unwrap_or_default();
    let name = name.trim_start_matches("*.").trim_start_matches("www.");
    let name = normalize(name)
        .ok()
        .filter(|n| n.contains('.') && !n.contains('*'))
        .ok_or_else(|| format!("`{}` isn't a domain (`shop.com`)", value.trim()))?;
    if name.ends_with(".test") || name.ends_with(".localhost") {
        return Err(format!(
            "`{name}` is this computer's name for the site, which always works: list the production domain"
        ));
    }
    if name
        .split('.')
        .all(|l| l.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(format!("`{name}` is an address, not a domain"));
    }
    Ok(name)
}

fn path(value: &str, target: bool) -> Result<String, String> {
    let value = value.trim();
    let ok = value.starts_with('/')
        && !value.contains("//")
        && !value
            .contains(|c: char| c.is_whitespace() || c.is_control() || "?#\\\"'`<>".contains(c))
        && !value.split('/').any(|s| s == "." || s == "..")
        && (value.matches(':').count() == value.matches(":subdomain").count());
    if !ok || (!target && value.contains(':')) {
        return Err(format!(
            "`{value}` isn't a path of the app: use `/admin`{}",
            if target {
                ", or `/tenants/:subdomain` for a `*` rule"
            } else {
                ""
            }
        ));
    }
    let trimmed = value.trim_end_matches('/');
    Ok(if trimmed.is_empty() { "/" } else { trimmed }.into())
}

pub fn check(config: &TransportConfig) -> Result<TransportConfig, String> {
    let mut domains: Vec<String> = Vec::new();
    for value in &config.domains {
        let name = domain(value)?;
        if !domains.contains(&name) {
            domains.push(name);
        }
    }
    let mut routes = BTreeMap::new();
    for (pattern, target) in &config.routes {
        let pattern = match pattern.trim() {
            "*" => "*".to_string(),
            other => normalize(other)?,
        };
        let target = path(target, true)?;
        if routes.insert(pattern.clone(), target).is_some() {
            return Err(format!("`{pattern}` is listed twice"));
        }
    }
    let ignore = config.ignore.iter().map(|p| path(p, false));
    Ok(TransportConfig {
        domains,
        routes,
        ignore: ignore.collect::<Result<_, _>>()?,
        trailing_slash: config.trailing_slash,
    })
}

pub fn text(config: &TransportConfig) -> String {
    let mut text = serde_json::to_string_pretty(config).unwrap_or_default();
    text.push('\n');
    text
}
