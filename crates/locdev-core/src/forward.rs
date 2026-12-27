//! Ports of programs LocDev doesn't run (a Docker container, a server in a
//! terminal) served at a `.test` address with HTTPS: under a name
//! (`shop.test`), or under the number itself (`8001.test`) with nothing to
//! set up.

use serde::{Deserialize, Serialize};

/// A name for a port. Kept until removed, whether or not anything listens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Forward {
    pub name: String,
    pub port: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForwardView {
    #[serde(flatten)]
    pub forward: Forward,
    pub domain: String,
    /// HTTPS once the local CA is trusted; `None` while the proxy is off.
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub https_url: Option<String>,
    /// Something listens on the port now.
    pub listening: bool,
    /// The container or program behind it, when known.
    #[serde(default)]
    pub source: Option<String>,
}

/// A port something on this computer listens on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenPort {
    pub port: u16,
    /// The program, as the system calls it (`node`, `com.docker.backend`).
    #[serde(default)]
    pub process: Option<String>,
    /// The Docker container that publishes it.
    #[serde(default)]
    pub container: Option<String>,
    #[serde(default)]
    pub image: Option<String>,
    /// A free name for it: the Compose project, the container or the folder
    /// the program runs in.
    pub suggested: String,
    /// `https://8001.test`, when the port has an address of its own.
    #[serde(default)]
    pub url: Option<String>,
    /// Probably a web server, not a database or a system service.
    pub web: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ForwardStatus {
    pub forwards: Vec<ForwardView>,
    /// Without the ports of LocDev itself, its sites and its services.
    pub open: Vec<OpenPort>,
    /// Whether the app asks about servers that appear.
    #[serde(default)]
    pub ask: bool,
    /// Servers it never asks about, because the user said so.
    #[serde(default)]
    pub skipped: usize,
}

/// Ports browsers refuse to open because other protocols live there (the
/// Fetch standard's "bad ports" above 1023). `<port>.test` mustn't be a way
/// around that for a web page.
const NOT_FOR_BROWSERS: [u16; 21] = [
    1719, 1720, 1723, 2049, 3659, 4045, 4190, 5060, 5061, 6000, 6566, 6665, 6666, 6667, 6668, 6669,
    6679, 6697, 10080, 10081, 10082,
];

/// The port a site-less name stands for: `8001` in `8001.test`. System ports
/// (below 1024) and the ones browsers block need a name instead.
pub fn port_label(name: &str) -> Option<u16> {
    let digits = !name.starts_with('0') && name.bytes().all(|b| b.is_ascii_digit());
    let port = digits.then(|| name.parse::<u16>().ok()).flatten()?;
    (port >= 1024 && !NOT_FOR_BROWSERS.contains(&port)).then_some(port)
}

/// Well-known ports of servers that don't speak HTTP.
const NOT_WEB_PORTS: [u16; 25] = [
    21, 22, 23, 25, 53, 110, 143, 389, 445, 465, 587, 631, 993, 995, 1025, 1433, 1521, 3306, 3389,
    5353, 5432, 5672, 6379, 11211, 27017,
];

const NOT_WEB_PROGRAMS: [&str; 22] = [
    "postgres",
    "mysql",
    "mariadb",
    "redis",
    "valkey",
    "mongo",
    "memcached",
    "rabbitmq",
    "beam.smp",
    "sshd",
    "systemd",
    "dnsmasq",
    "cupsd",
    "rapportd",
    "controlcenter",
    "svchost",
    "lsass",
    "wininit",
    "services.exe",
    "spoolsv",
    "spotify",
    "discord",
];

/// Whether `port` looks like a web server, from its number and the program
/// or image behind it. Only orders the list: any port can be forwarded.
pub fn looks_web(port: u16, source: Option<&str>) -> bool {
    let source = source.unwrap_or_default().to_ascii_lowercase();
    !NOT_WEB_PORTS.contains(&port) && !NOT_WEB_PROGRAMS.iter().any(|p| source.contains(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_that_are_ports() {
        assert_eq!(port_label("8001"), Some(8001));
        assert_eq!(port_label("65535"), Some(65535));
        for name in [
            "", "0", "80", "1023", "08001", "+8001", "65536", "8001a", "6000",
        ] {
            assert_eq!(port_label(name), None, "{name}");
        }
    }

    #[test]
    fn databases_are_not_web_servers() {
        assert!(looks_web(8001, Some("nginx:alpine")));
        assert!(looks_web(8001, None));
        assert!(!looks_web(5432, None));
        assert!(!looks_web(5433, Some("postgres:17")));
    }
}
