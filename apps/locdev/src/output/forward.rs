//! Rendering for `locdev forward …`.

use locdev_core::forward::{ForwardStatus, ForwardView};

use super::{Output, Style};

impl Output {
    /// What a port just became.
    pub fn forwarded(&self, forwards: &[ForwardView]) {
        if self.json {
            self.print_json(forwards);
            return;
        }
        for f in forwards {
            self.forward(f);
            if let Some(https) = f.https_url.as_ref().filter(|u| f.url.as_ref() != Some(u)) {
                let hint = format!("{https} works without a warning after `locdev tls trust`.");
                println!("{}", self.paint(Style::Dim, &hint));
            }
        }
    }

    fn forward(&self, f: &ForwardView) {
        let state = match (&f.source, f.listening) {
            (_, false) => self.paint(Style::Yellow, "nothing listens there now"),
            (Some(source), true) => self.paint(Style::Dim, source),
            (None, true) => String::new(),
        };
        println!(
            "{} → port {}  {state}",
            self.paint(Style::Bold, f.url.as_deref().unwrap_or(&f.domain)),
            f.forward.port,
        );
    }

    pub fn forwards(&self, status: &ForwardStatus, all: bool) {
        if self.json {
            self.print_json(status);
            return;
        }
        for f in &status.forwards {
            self.forward(f);
        }
        let named = |port: u16| status.forwards.iter().any(|f| f.forward.port == port);
        let (shown, hidden): (Vec<_>, Vec<_>) = status
            .open
            .iter()
            .filter(|o| !named(o.port))
            .partition(|o| all || o.web);
        if !status.forwards.is_empty() && !shown.is_empty() {
            println!();
        }
        if !shown.is_empty() {
            println!("Open on this computer:");
        }
        for o in &shown {
            println!(
                "  {:<6} {:<28} {}",
                o.port,
                o.container
                    .as_deref()
                    .or(o.process.as_deref())
                    .unwrap_or("another user's program"),
                self.paint(Style::Dim, o.url.as_deref().unwrap_or("needs a name")),
            );
        }
        if let Some(first) = shown.first() {
            println!(
                "{}",
                self.paint(
                    Style::Dim,
                    &format!(
                        "`locdev forward {} {}` gives one a name.",
                        first.port, first.suggested
                    )
                )
            );
        } else if status.forwards.is_empty() {
            println!("No web server is running outside LocDev.");
        }
        if !hidden.is_empty() {
            println!(
                "{}",
                self.paint(
                    Style::Dim,
                    &format!(
                        "{} more, probably not web servers: `locdev forward list --all`.",
                        hidden.len()
                    )
                )
            );
        }
    }
}
