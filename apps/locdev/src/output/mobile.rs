use locdev_core::mobile::MobileStatus;
use locdev_core::model::now_ms;

use super::lan::blocks;
use super::{Output, Style, uptime};

fn access(full: bool) -> &'static str {
    if full {
        "edits and runs commands"
    } else {
        "sees, starts and stops"
    }
}

impl Output {
    pub fn mobile_pairing(&self, status: &MobileStatus) {
        if self.json {
            self.print_json(status);
            return;
        }
        let Some(pairing) = &status.pairing else {
            return;
        };
        let Some(first) = pairing.addresses.first() else {
            println!(
                "{}",
                self.paint(
                    Style::Yellow,
                    "This computer isn't on a local network: connect it to the same Wi-Fi as the phone."
                )
            );
            return;
        };
        for line in blocks(&first.qr) {
            println!("  {line}");
        }
        println!("  Scan it in the LocDev app on the phone, or type:");
        for address in &pairing.addresses {
            let ip = address.url.split('/').nth(3).unwrap_or_default();
            println!(
                "  address     {}  {}",
                self.paint(Style::Bold, ip),
                self.paint(Style::Dim, &address.interface)
            );
        }
        println!("  code        {}", self.paint(Style::Bold, &pairing.code));
        println!(
            "  check that the phone shows {}",
            self.paint(Style::Bold, &pairing.pin)
        );
        let minutes = pairing.expires_at.saturating_sub(now_ms()).div_ceil(60_000);
        println!(
            "  {}",
            self.paint(
                Style::Dim,
                &format!(
                    "One phone, {minutes} minutes. It {}. Same Wi-Fi, and let locdevd through the firewall if asked.",
                    access(pairing.full)
                )
            )
        );
    }

    pub fn mobile(&self, status: &MobileStatus) {
        if self.json {
            self.print_json(status);
            return;
        }
        if let Some(error) = &status.error {
            println!("{}", self.paint(Style::Red, error));
        } else if !status.enabled {
            println!("Phones can't connect. `locdev mobile pair` turns it on and pairs one.");
        } else if status.devices.is_empty() {
            println!("No phone is paired. `locdev mobile pair` shows the code.");
        }
        for device in &status.devices {
            let seen = if device.online {
                self.paint(Style::Green, "connected")
            } else {
                self.paint(Style::Dim, &format!("{} ago", uptime(device.last_seen)))
            };
            println!(
                "{:<20} {} · {} · {seen}",
                device.name,
                self.paint(Style::Dim, &device.id),
                access(device.full)
            );
        }
    }
}
