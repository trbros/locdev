//! Sites open to the local network (`locdev lan`, "Open on your phone"):
//! each on a port of its own, only while someone keeps it open.

use serde::{Deserialize, Serialize};

/// An address of a shared site for other devices.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LanAddress {
    /// `http://192.168.0.7:8800`
    pub url: String,
    /// The network it belongs to, as the system calls it (`wlan0`, `Wi-Fi`).
    pub interface: String,
    /// The URL as a QR code: one string per row, `1` for a dark square.
    #[serde(default)]
    pub qr: Vec<String>,
}

/// A device that opened the site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanDevice {
    pub ip: String,
    /// Unix milliseconds.
    pub last_seen: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LanShare {
    pub site: String,
    pub port: u16,
    /// The port of its asset server (Vite in a Laravel site).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub helper_port: Option<u16>,
    /// The likeliest first; empty while the computer has no network.
    pub addresses: Vec<LanAddress>,
    /// Unix milliseconds.
    pub started_at: u64,
    /// The latest first.
    #[serde(default)]
    pub devices: Vec<LanDevice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LanStatus {
    pub shares: Vec<LanShare>,
    /// This computer has an address on a local network.
    pub connected: bool,
}
