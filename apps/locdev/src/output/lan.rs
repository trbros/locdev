//! Rendering for `locdev lan …`.

use locdev_core::lan::LanStatus;

use super::{Output, Style, uptime};

impl Output {
    /// `code`: with the QR code of the first address.
    pub fn lan(&self, status: &LanStatus, code: bool) {
        if self.json {
            self.print_json(status);
            return;
        }
        if status.shares.is_empty() {
            println!("No site is open to the network. `locdev lan start <site>` opens one.");
        }
        for share in &status.shares {
            println!(
                "{:<16} {} · {}",
                share.site,
                self.paint(Style::Green, "open to the network"),
                uptime(share.started_at)
            );
            for (i, address) in share.addresses.iter().enumerate() {
                let style = if i == 0 { Style::Bold } else { Style::Dim };
                println!(
                    "  {}  {}",
                    self.paint(style, &address.url),
                    self.paint(Style::Dim, &address.interface)
                );
            }
            if let Some(first) = share.addresses.first().filter(|_| code) {
                println!();
                for line in blocks(&first.qr) {
                    println!("  {line}");
                }
                println!(
                    "  {}",
                    self.paint(
                        Style::Dim,
                        "Point the phone's camera at the code. Same Wi-Fi, and let locdevd through the firewall if asked."
                    )
                );
            }
            for device in &share.devices {
                println!(
                    "  {} {} · {} ago",
                    self.paint(Style::Green, "device"),
                    device.ip,
                    uptime(device.last_seen)
                );
            }
        }
        if !status.connected {
            println!(
                "{}",
                self.paint(
                    Style::Yellow,
                    "This computer isn't on a local network: connect it to the same Wi-Fi as the phone."
                )
            );
        }
    }
}

/// Two rows per line of text, with the quiet border scanners need. Black on
/// white whatever the terminal's colors: many readers fail on inverted codes.
pub(super) fn blocks(rows: &[String]) -> Vec<String> {
    let width = rows.len();
    if width == 0 {
        return Vec::new();
    }
    let dark = |x: usize, y: usize| {
        (2..width + 2).contains(&x)
            && (2..width + 2).contains(&y)
            && rows[y - 2].as_bytes()[x - 2] == b'1'
    };
    (0..width + 4)
        .step_by(2)
        .map(|y| {
            let line: String = (0..width + 4)
                .map(|x| match (dark(x, y), dark(x, y + 1)) {
                    (true, true) => '█',
                    (true, false) => '▀',
                    (false, true) => '▄',
                    (false, false) => ' ',
                })
                .collect();
            format!("\x1b[30;107m{line}\x1b[0m")
        })
        .collect()
}
