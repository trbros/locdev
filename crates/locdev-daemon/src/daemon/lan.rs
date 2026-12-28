//! Sites open to the local network (`locdev lan`, "Open on your phone").
//! Off until asked for, one port per site, and gone when LocDev stops: the
//! usual proxy never leaves loopback.

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::sync::{Arc, Mutex, OnceLock};

use locdev_core::AppError;
use locdev_core::lan::{LanAddress, LanDevice, LanShare, LanStatus};
use locdev_core::model::now_ms;
use locdev_core::protocol::{Request, Response};
use locdev_proxy::lan::{Lan, Part};
use qrcode::{Color, EcLevel, QrCode};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;
use tracing::info;

use super::Daemon;

/// Ports for the network, away from the sites' own.
const PORTS: std::ops::Range<u16> = 8800..8900;

struct Open {
    port: u16,
    helper_port: Option<u16>,
    started_at: u64,
    tasks: Vec<JoinHandle<()>>,
}

impl Drop for Open {
    fn drop(&mut self) {
        for task in &self.tasks {
            task.abort();
        }
    }
}

#[derive(Default)]
pub struct LanState {
    server: OnceLock<Arc<Lan>>,
    open: Mutex<BTreeMap<String, Open>>,
    /// The port each site had, so its address (and the phone's bookmark)
    /// stays while LocDev runs.
    last: Mutex<BTreeMap<String, u16>>,
}

impl Daemon {
    pub fn lan_ready(&self, failures: locdev_proxy::Failures) {
        let _ = self.lan.server.set(Lan::new(self.routes(), Some(failures)));
    }

    async fn lan_start(&self, site: &str) -> Result<(), AppError> {
        let project = self.project(site).await?;
        let server = self
            .lan
            .server
            .get()
            .cloned()
            .ok_or_else(|| AppError::internal("the proxy isn't up yet"))?;
        if self.lan.open.lock().unwrap().contains_key(site) {
            return Ok(());
        }
        let before = self.lan.last.lock().unwrap().get(site).copied();
        let (listener, port) = listen(before).await?;
        {
            let mut open = self.lan.open.lock().unwrap();
            // Asked for twice at the same moment.
            if open.contains_key(site) {
                return Ok(());
            }
            let task = tokio::spawn(server.serve(listener, site.to_string(), Part::Site));
            info!(site, port, "open to the local network");
            self.lan.last.lock().unwrap().insert(site.to_string(), port);
            open.insert(
                site.to_string(),
                Open {
                    port,
                    helper_port: None,
                    started_at: now_ms(),
                    tasks: vec![task],
                },
            );
        }
        if project.dev_server.is_some_and(|d| d.port.is_some()) {
            self.lan_helper(site).await;
        }
        Ok(())
    }

    /// The site's asset server has a port: if the site is open to the
    /// network, the pages need that one too.
    pub(super) async fn lan_helper(&self, site: &str) {
        let missing =
            |open: &BTreeMap<String, Open>| open.get(site).is_some_and(|o| o.helper_port.is_none());
        if !missing(&self.lan.open.lock().unwrap()) {
            return;
        }
        let Some(server) = self.lan.server.get().cloned() else {
            return;
        };
        let Ok((listener, port)) = listen(None).await else {
            return;
        };
        let mut open = self.lan.open.lock().unwrap();
        if missing(&open)
            && let Some(open) = open.get_mut(site)
        {
            open.helper_port = Some(port);
            open.tasks.push(tokio::spawn(server.serve(
                listener,
                site.to_string(),
                Part::Helper,
            )));
        }
    }

    pub(super) fn lan_stop(&self, site: &str) -> bool {
        let known = self.lan.open.lock().unwrap().remove(site).is_some();
        if known {
            info!(site, "closed to the local network");
        }
        known
    }

    fn lan_status(&self) -> LanStatus {
        let addresses = addresses();
        let shares = self
            .lan
            .open
            .lock()
            .unwrap()
            .iter()
            .map(|(site, open)| LanShare {
                site: site.clone(),
                port: open.port,
                helper_port: open.helper_port,
                addresses: addresses
                    .iter()
                    .map(|(ip, interface)| {
                        let url = format!("http://{ip}:{}", open.port);
                        LanAddress {
                            qr: qr(&url),
                            url,
                            interface: interface.clone(),
                        }
                    })
                    .collect(),
                started_at: open.started_at,
                devices: self
                    .lan
                    .server
                    .get()
                    .map(|lan| lan.devices(site))
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(ip, last_seen)| LanDevice {
                        ip: ip.to_canonical().to_string(),
                        last_seen,
                    })
                    .collect(),
            })
            .collect();
        LanStatus {
            shares,
            connected: !addresses.is_empty(),
        }
    }

    pub(super) async fn lan_request(&self, request: Request) -> Result<Response, AppError> {
        match request {
            Request::LanStart { site } => self.lan_start(&site).await?,
            Request::LanStop { site } if !self.lan_stop(&site) => {
                return Err(AppError::not_found(format!(
                    "{site} isn't open to the network"
                )));
            }
            _ => {}
        }
        Ok(Response::LanShares(self.lan_status()))
    }
}

/// The first free port of the range, `before` if it still is.
async fn listen(before: Option<u16>) -> Result<(TcpListener, u16), AppError> {
    for port in before.into_iter().chain(PORTS) {
        // Windows lets this port be taken on every address while another
        // program has it on loopback.
        if std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_err() {
            continue;
        }
        if let Ok(listener) = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).await {
            return Ok((listener, port));
        }
    }
    Err(AppError::internal(format!(
        "no free port between {} and {}",
        PORTS.start,
        PORTS.end - 1
    )))
}

/// This computer's addresses on local networks, the likeliest first: the one
/// it reaches the internet through, then the others; those of virtual
/// machines, containers and VPNs only when there is nothing else.
pub(super) fn addresses() -> Vec<(Ipv4Addr, String)> {
    let main = main_address();
    let mut found: Vec<(u8, Ipv4Addr, String)> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter(|i| !i.is_loopback())
        .filter_map(|i| match i.ip() {
            IpAddr::V4(ip) if ip.is_private() => {
                let rank = match (is_virtual(&i.name), Some(ip) == main) {
                    (true, _) => 2,
                    (false, true) => 0,
                    (false, false) => 1,
                };
                Some((rank, ip, i.name))
            }
            _ => None,
        })
        .collect();
    found.sort();
    found.dedup_by_key(|(_, ip, _)| *ip);
    let physical = found.iter().any(|(rank, ..)| *rank < 2);
    found
        .into_iter()
        .filter(|(rank, ..)| !physical || *rank < 2)
        .map(|(_, ip, name)| (ip, name))
        .collect()
}

/// The address the system would leave through. Connecting a UDP socket only
/// picks the route; nothing is sent.
fn main_address() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) => Some(ip),
        IpAddr::V6(_) => None,
    }
}

fn is_virtual(interface: &str) -> bool {
    let name = interface.to_ascii_lowercase();
    [
        "docker",
        "br-",
        "veth",
        "virbr",
        "vmnet",
        "vboxnet",
        "tun",
        "tap",
        "utun",
        "wg",
        "zt",
        "tailscale",
        "podman",
        "cni",
        "lxc",
        "lxd",
        "bridge",
    ]
    .iter()
    .any(|prefix| name.starts_with(prefix))
        || [
            "vethernet",
            "virtualbox",
            "vmware",
            "wsl",
            "hyper-v",
            "openvpn",
            "wireguard",
            "nordlynx",
            "zerotier",
        ]
        .iter()
        .any(|part| name.contains(part))
}

pub(super) fn qr(url: &str) -> Vec<String> {
    let Ok(code) = QrCode::with_error_correction_level(url, EcLevel::M) else {
        return Vec::new();
    };
    code.to_colors()
        .chunks(code.width())
        .map(|row| {
            row.iter()
                .map(|c| if *c == Color::Dark { '1' } else { '0' })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_networks_before_virtual_ones() {
        for name in [
            "docker0",
            "vEthernet (WSL)",
            "utun3",
            "VMware Network Adapter",
        ] {
            assert!(is_virtual(name), "{name}");
        }
        for name in ["wlan0", "Wi-Fi", "en0", "eth0", "enp3s0", "Ethernet"] {
            assert!(!is_virtual(name), "{name}");
        }
    }

    #[test]
    fn the_code_is_a_square_with_its_corners() {
        let rows = qr("http://192.168.0.7:8800");
        assert!(rows.len() >= 21 && rows.iter().all(|r| r.len() == rows.len()));
        assert!(rows[0].starts_with("1111111") && rows[0].ends_with("1111111"));
        assert!(rows[rows.len() - 1].starts_with("1111111"));
    }
}
