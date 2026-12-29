//! LocDev on the phone: the app on the same network, paired by a code shown
//! on this computer. Off until turned on.

use serde::{Deserialize, Serialize};

use crate::lan::LanAddress;

/// The app looks for the computer at this port.
pub const PORT: u16 = 47831;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MobileStatus {
    pub enabled: bool,
    pub port: u16,
    /// Why it isn't listening although it's on.
    #[serde(default)]
    pub error: Option<String>,
    /// The code on offer right now.
    #[serde(default)]
    pub pairing: Option<MobilePairing>,
    pub devices: Vec<MobileDevice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MobilePairing {
    /// Six digits, for typing instead of scanning.
    pub code: String,
    /// The start of the certificate's fingerprint, compared when typing.
    pub pin: String,
    /// `locdev://pair/…` per address, with its QR code; the likeliest first.
    pub addresses: Vec<LanAddress>,
    /// Unix milliseconds.
    pub expires_at: u64,
    pub full: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileDevice {
    pub id: String,
    pub name: String,
    /// Unix milliseconds.
    pub paired_at: u64,
    #[serde(default)]
    pub last_seen: u64,
    #[serde(default)]
    pub online: bool,
    /// May edit files, run commands and change settings, not only watch,
    /// start and stop.
    pub full: bool,
}

/// An entry of a site's folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteFile {
    pub name: String,
    pub dir: bool,
    #[serde(default)]
    pub size: u64,
    /// Unix milliseconds; 0 when the system doesn't say.
    #[serde(default)]
    pub modified: u64,
}

/// A text file of a site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteFileText {
    /// From the site's folder, with `/`.
    pub path: String,
    pub text: String,
    /// Changes with the contents; writing asks for the one that was read.
    pub version: String,
}
