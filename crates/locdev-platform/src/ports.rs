//! Who is on a port, and what a process is: used to explain a "port in use"
//! failure and to recognise processes a previous daemon left behind. Read
//! only; nothing here signals or changes a process.

#[cfg(target_os = "linux")]
use std::collections::HashMap;
use std::collections::{BTreeMap, HashSet};
use std::process::Stdio;

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortOwner {
    pub pid: u32,
    pub name: String,
}

/// A port open on this computer's loopback, and the process behind it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listener {
    pub port: u16,
    pub pid: Option<u32>,
    pub name: Option<String>,
    /// The folder the process runs in.
    pub cwd: Option<std::path::PathBuf>,
}

/// Every TCP port reachable at `localhost`, by port. The process is unknown
/// when it belongs to another user (Docker's proxy on Linux, for one).
pub fn listeners() -> Vec<Listener> {
    let mut found: BTreeMap<u16, Option<u32>> = BTreeMap::new();
    for (port, pid) in listening() {
        let known = found.entry(port).or_default();
        *known = known.or(pid);
    }
    let pids: Vec<Pid> = found
        .values()
        .flatten()
        .map(|pid| Pid::from_u32(*pid))
        .collect();
    let system = System::new().ok().map(|mut system| {
        system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&pids),
            true,
            ProcessRefreshKind::nothing().with_cwd(UpdateKind::Always),
        );
        system
    });
    found
        .into_iter()
        .map(|(port, pid)| {
            let process = pid.and_then(|pid| system.as_ref()?.process(Pid::from_u32(pid)));
            Listener {
                port,
                pid,
                name: process.map(|p| p.name().to_string_lossy().into_owned()),
                cwd: process.and_then(|p| p.cwd()).map(|cwd| cwd.to_path_buf()),
            }
        })
        .collect()
}

/// The process listening on `127.0.0.1:port` (or any address), if it can be
/// found. Other users' processes may be invisible without privileges.
pub fn owner(port: u16) -> Option<PortOwner> {
    let pid = listening_pid(port)?;
    let Ok(mut system) = System::new() else {
        return Some(PortOwner {
            pid,
            name: "an unknown process".into(),
        });
    };
    let pid_ = Pid::from_u32(pid);
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid_]),
        true,
        ProcessRefreshKind::nothing(),
    );
    let name = system
        .process(pid_)
        .map(|p| p.name().to_string_lossy().into_owned())
        .unwrap_or_else(|| "an unknown process".into());
    Some(PortOwner { pid, name })
}

/// Whether `pid` is alive and its command line contains `command` (the
/// shell LocDev started it with carries the command as an argument).
pub fn process_matches(pid: u32, command: &str) -> bool {
    let Ok(mut system) = System::new() else {
        return false;
    };
    let pid = Pid::from_u32(pid);
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
    );
    system.process(pid).is_some_and(|p| {
        let line: Vec<String> = p
            .cmd()
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        line.join(" ").contains(command)
    })
}

/// CPU (percent of one core) and resident memory (bytes) of process trees,
/// summed from each root down. Sampled twice, `interval` apart, since CPU use
/// is a rate.
pub fn tree_usage(roots: &[u32], interval: std::time::Duration) -> Vec<Option<(f32, u64)>> {
    let Ok(mut system) = System::new() else {
        return vec![None; roots.len()];
    };
    let kind = ProcessRefreshKind::nothing().with_cpu().with_memory();
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
    std::thread::sleep(interval.max(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL));
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);

    roots
        .iter()
        .map(|&root| {
            let root = Pid::from_u32(root);
            system.process(root)?;
            let (mut cpu, mut memory) = (0.0, 0);
            // On Linux every thread is listed too, with its process's memory;
            // count processes only.
            for (pid, process) in system
                .processes()
                .iter()
                .filter(|(_, p)| p.thread_kind().is_none())
            {
                // Walk up from every process: is `root` an ancestor?
                if has_ancestor(*pid, root, |current| {
                    system.process(current).and_then(|p| p.parent())
                }) {
                    cpu += process.cpu_usage();
                    memory += process.memory();
                }
            }
            Some((cpu, memory))
        })
        .collect()
}

fn has_ancestor(pid: Pid, root: Pid, parent: impl Fn(Pid) -> Option<Pid>) -> bool {
    // Windows can reuse a dead parent's PID, making a snapshot look cyclic.
    let mut visited = HashSet::new();
    let mut at = Some(pid);
    while let Some(current) = at {
        if current == root {
            return true;
        }
        if !visited.insert(current) {
            break;
        }
        at = parent(current);
    }
    false
}

/// The process on `port`, on any address.
fn listening_pid(port: u16) -> Option<u32> {
    #[cfg(target_os = "macos")]
    let table = lsof(&format!("-iTCP:{port}"));
    #[cfg(not(target_os = "macos"))]
    let table = listening_where(|p, _| p == port);
    table
        .into_iter()
        .find_map(|(p, pid)| pid.filter(|_| p == port))
}

/// Ports open on loopback, with their process when it can be known.
fn listening() -> Vec<(u16, Option<u32>)> {
    #[cfg(target_os = "macos")]
    return lsof("-iTCP");
    #[cfg(not(target_os = "macos"))]
    listening_where(|_, address| reaches_loopback(address))
}

/// Whether a server on `address` answers at `localhost`.
#[cfg(any(windows, target_os = "linux", target_os = "macos", test))]
fn reaches_loopback(address: std::net::IpAddr) -> bool {
    let address = address.to_canonical();
    address.is_unspecified() || address.is_loopback()
}

#[cfg(target_os = "linux")]
fn listening_where(wanted: impl Fn(u16, std::net::IpAddr) -> bool) -> Vec<(u16, Option<u32>)> {
    // /proc/net/tcp{,6}: `sl local rem st ... inode`; LISTEN is state 0A.
    let mut sockets: HashMap<String, u16> = HashMap::new();
    for table in ["/proc/net/tcp", "/proc/net/tcp6"] {
        let Ok(text) = std::fs::read_to_string(table) else {
            continue;
        };
        for line in text.lines().skip(1) {
            let fields: Vec<&str> = line.split_whitespace().collect();
            let (Some(local), Some(&"0A"), Some(inode)) =
                (fields.get(1), fields.get(3), fields.get(9))
            else {
                continue;
            };
            if let Some((address, port)) = proc_address(local)
                && wanted(port, address)
            {
                sockets.insert(format!("socket:[{inode}]"), port);
            }
        }
    }
    let mut found: Vec<(u16, Option<u32>)> = Vec::new();
    let processes = std::fs::read_dir("/proc").into_iter().flatten().flatten();
    for entry in processes {
        if sockets.is_empty() {
            break;
        }
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|n| n.parse::<u32>().ok())
        else {
            continue;
        };
        let Ok(fds) = std::fs::read_dir(entry.path().join("fd")) else {
            continue;
        };
        for fd in fds.flatten() {
            if let Ok(target) = std::fs::read_link(fd.path())
                && let Some(port) = target.to_str().and_then(|t| sockets.remove(t))
            {
                found.push((port, Some(pid)));
            }
        }
    }
    found.extend(sockets.into_values().map(|port| (port, None)));
    found
}

/// `0100007F:1F90`: 32-bit words in the machine's byte order, then the port.
#[cfg(target_os = "linux")]
fn proc_address(raw: &str) -> Option<(std::net::IpAddr, u16)> {
    let (address, port) = raw.split_once(':')?;
    let port = u16::from_str_radix(port, 16).ok()?;
    let mut bytes = Vec::with_capacity(16);
    for at in (0..address.len()).step_by(8) {
        let word = u32::from_str_radix(address.get(at..at + 8)?, 16).ok()?;
        bytes.extend(word.to_ne_bytes());
    }
    let address = match <[u8; 4]>::try_from(bytes.as_slice()) {
        Ok(v4) => std::net::IpAddr::from(v4),
        Err(_) => std::net::IpAddr::from(<[u8; 16]>::try_from(bytes.as_slice()).ok()?),
    };
    Some((address, port))
}

#[cfg(target_os = "macos")]
fn lsof(internet: &str) -> Vec<(u16, Option<u32>)> {
    run("lsof", &["-nP", internet, "-sTCP:LISTEN", "-Fpn"])
        .map(|text| parse_lsof(&text))
        .unwrap_or_default()
}

/// `lsof -Fpn`: a `p<pid>` line, then one `n<address>:<port>` per socket
/// (and an `f` line for each, which nobody asked for).
#[cfg(any(target_os = "macos", test))]
fn parse_lsof(text: &str) -> Vec<(u16, Option<u32>)> {
    let mut pid = None;
    let mut found = Vec::new();
    for line in text.lines() {
        if let Some(value) = line.strip_prefix('p') {
            pid = value.parse().ok();
        } else if let Some((address, port)) =
            line.strip_prefix('n').and_then(|n| n.rsplit_once(':'))
        {
            let local = address == "*"
                || address
                    .trim_matches(['[', ']'])
                    .parse()
                    .is_ok_and(reaches_loopback);
            if let Some(port) = port.parse().ok().filter(|_| local) {
                found.push((port, pid));
            }
        }
    }
    found
}

#[cfg(windows)]
fn listening_where(wanted: impl Fn(u16, std::net::IpAddr) -> bool) -> Vec<(u16, Option<u32>)> {
    run("netstat", &["-ano"])
        .map(|text| parse_netstat(&text, wanted))
        .unwrap_or_default()
}

/// `TCP  0.0.0.0:8001  0.0.0.0:0  LISTENING  4321`. The state is translated
/// in some Windows languages; only a listening socket has port 0 on the
/// other side.
#[cfg(any(windows, test))]
fn parse_netstat(
    text: &str,
    wanted: impl Fn(u16, std::net::IpAddr) -> bool,
) -> Vec<(u16, Option<u32>)> {
    text.lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            let [protocol, local, remote, .., pid] = fields.as_slice() else {
                return None;
            };
            if *protocol != "TCP" || !remote.ends_with(":0") {
                return None;
            }
            let local: std::net::SocketAddr = local.parse().ok()?;
            wanted(local.port(), local.ip()).then(|| (local.port(), pid.parse().ok()))
        })
        .collect()
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn listening_where(_: impl Fn(u16, std::net::IpAddr) -> bool) -> Vec<(u16, Option<u32>)> {
    Vec::new()
}

#[allow(dead_code)]
fn run(program: &str, args: &[&str]) -> Option<String> {
    let output = locdev_core::process::command(program)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_our_own_listener() {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        // Linux, macOS and Windows all find this process; elsewhere it's None.
        if let Some(owner) = owner(port) {
            assert_eq!(owner.pid, std::process::id());
        }
        assert!(owner(1).is_none() || cfg!(not(target_os = "linux")));
    }

    #[test]
    fn lists_open_ports() {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let all = listeners();
        if cfg!(any(target_os = "linux", target_os = "macos", windows)) {
            let mine = all.iter().find(|l| l.port == port).expect("our own port");
            assert_eq!(mine.pid, Some(std::process::id()));
            assert!(mine.name.is_some());
        }
        assert!(all.is_sorted_by(|a, b| a.port < b.port), "one per port");
    }

    #[test]
    fn reads_netstat_in_any_language() {
        let text = "\r
Conexões ativas\r
\r
  Proto  Endereço local         Endereço externo       Estado          PID\r
  TCP    0.0.0.0:8001           0.0.0.0:0              ESCUTANDO       4321\r
  TCP    127.0.0.1:5173         0.0.0.0:0              LISTENING       12\r
  TCP    192.168.0.7:139        0.0.0.0:0              LISTENING       4\r
  TCP    127.0.0.1:50100        127.0.0.1:8001         ESTABLISHED     99\r
  TCP    [::1]:3000             [::]:0                 LISTENING       77\r
  UDP    0.0.0.0:5353           *:*                                    8\r
";
        assert_eq!(
            parse_netstat(text, |_, address| reaches_loopback(address)),
            [(8001, Some(4321)), (5173, Some(12)), (3000, Some(77))]
        );
    }

    #[test]
    fn reads_lsof() {
        let text = "p501\nf12\nn*:8001\nf13\nn[::1]:5173\np77\nf3\nn192.168.0.7:9000\nf4\nn127.0.0.1:3000\n";
        assert_eq!(
            parse_lsof(text),
            [(8001, Some(501)), (5173, Some(501)), (3000, Some(77))]
        );
    }

    #[test]
    fn matches_command_lines() {
        let me = std::process::id();
        let exe = std::env::current_exe().unwrap();
        let name = exe.file_name().unwrap().to_string_lossy().into_owned();
        assert!(process_matches(me, &name));
        assert!(!process_matches(me, "definitely-not-in-the-command-line"));
    }

    #[test]
    fn ancestry_handles_cycles_and_missing_parents() {
        let pid = Pid::from_u32;
        let parent = |current: Pid| match current.as_u32() {
            10 => Some(pid(20)),
            20 => Some(pid(30)),
            30 => Some(pid(20)),
            40 => Some(pid(40)),
            _ => None,
        };
        assert!(has_ancestor(pid(10), pid(10), parent));
        assert!(has_ancestor(pid(10), pid(30), parent));
        assert!(!has_ancestor(pid(10), pid(99), parent));
        assert!(!has_ancestor(pid(40), pid(99), parent));
        assert!(!has_ancestor(pid(50), pid(99), parent));
    }

    #[test]
    fn measures_a_tree() {
        let usage = tree_usage(
            &[std::process::id(), u32::MAX - 7],
            std::time::Duration::from_millis(10),
        );
        let (_, memory) = usage[0].expect("own process");
        assert!(memory > 0);
        assert!(usage[1].is_none());
    }
}
