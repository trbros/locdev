//! Rendering for `locdev webhook …`.

use locdev_core::webhooks::{
    SignatureCheck, SignatureState, WebhookDetail, WebhookSample, WebhookSite, WebhookSource,
    WebhookSummary,
};

use super::mail::{size, when};
use super::{Output, Style};

fn signature(check: &SignatureCheck) -> (Style, String) {
    let variable = check.variable.as_deref().unwrap_or("the secret");
    match check.state {
        SignatureState::Valid => (Style::Green, format!("valid ({variable})")),
        SignatureState::Invalid => (Style::Red, format!("doesn't match {variable}")),
        SignatureState::NoSecret => (
            Style::Yellow,
            "not checked: the site has no secret for this service".into(),
        ),
        SignatureState::Unsigned => (Style::Yellow, "it came without one".into()),
        SignatureState::Unknown => (Style::Dim, "not one LocDev can check".into()),
    }
}

impl Output {
    fn webhook_status(&self, status: Option<u16>, error: Option<&str>) -> String {
        match (status, error) {
            (Some(status), _) if status < 400 => self.paint(Style::Green, &status.to_string()),
            (Some(status), _) => self.paint(Style::Red, &status.to_string()),
            (None, Some(_)) => self.paint(Style::Red, "---"),
            (None, None) => self.paint(Style::Dim, "..."),
        }
    }

    pub fn webhooks(&self, webhooks: &[WebhookSummary]) {
        if self.json {
            return self.print_json(&webhooks);
        }
        if webhooks.is_empty() {
            return self.note("No webhooks yet. `locdev tunnel start` gives the site a public address; `locdev webhook send` makes one up.");
        }
        for w in webhooks {
            println!(
                "{}  {}  {}  {:<14} {}  {}",
                w.id,
                self.paint(Style::Dim, &when(w.at)),
                self.webhook_status(w.status, w.error.as_deref()),
                w.provider.label(),
                w.event.as_deref().unwrap_or("-"),
                self.paint(Style::Dim, &w.path),
            );
        }
    }

    /// Only how the last delivery went.
    pub fn webhook_answer(&self, w: &WebhookDetail) {
        if self.json {
            return self.print_json(w);
        }
        let Some(d) = w.deliveries.first() else {
            return;
        };
        println!(
            "{}  {} {}  {} ms",
            self.webhook_status(d.status, d.error.as_deref()),
            w.summary.method,
            w.summary.path,
            d.ms
        );
        if let Some(error) = &d.error {
            println!("     {}", self.paint(Style::Red, error));
        }
        for line in d.body.lines().take(20) {
            println!("     {line}");
        }
        self.note(&format!("Kept as {}.", w.summary.id));
    }

    pub fn webhook(&self, w: &WebhookDetail) {
        if self.json {
            return self.print_json(w);
        }
        let s = &w.summary;
        println!(
            "{} · {}",
            s.provider.label(),
            s.event.as_deref().unwrap_or("webhook")
        );
        println!("  {} {}  {}", s.method, s.path, size(s.size));
        let source = match s.source {
            WebhookSource::Tunnel => "the site's public address",
            WebhookSource::Local => "this computer",
            WebhookSource::Sample => "a LocDev sample",
            WebhookSource::Edited => "an edited one",
        };
        println!("  received {} from {source}", when(s.at));
        let (style, text) = signature(&w.signature);
        println!("  signature: {}", self.paint(style, &text));
        println!();
        for (name, value) in &w.headers {
            println!("  {}: {value}", self.paint(Style::Dim, name));
        }
        println!();
        match &w.body {
            Some(body) => println!("{body}"),
            None => println!("{}", self.paint(Style::Dim, "(not text)")),
        }
        for d in &w.deliveries {
            println!();
            println!(
                "{}  {}  {} ms{}{}",
                self.webhook_status(d.status, d.error.as_deref()),
                when(d.at),
                d.ms,
                if d.replay { "  sent again" } else { "" },
                if d.signed { "  new signature" } else { "" },
            );
            if let Some(error) = &d.error {
                println!("     {}", self.paint(Style::Red, error));
            }
            for line in d.body.lines().take(20) {
                println!("     {line}");
            }
        }
    }

    pub fn webhook_samples(&self, samples: &[WebhookSample]) {
        if self.json {
            return self.print_json(&samples);
        }
        for s in samples {
            println!("{:<14} {}", s.provider.id().replace('_', "-"), s.event);
        }
    }

    pub fn webhook_site(&self, site: &WebhookSite) {
        if self.json {
            return self.print_json(site);
        }
        println!("{}", site.name);
        if site.settings.paths.is_empty() {
            println!("  paths: only services LocDev recognizes");
        }
        for path in &site.settings.paths {
            println!("  path   {path}");
        }
        for secret in &site.secrets {
            let state = if secret.found {
                self.paint(Style::Green, "found")
            } else {
                self.paint(Style::Red, "not in the site's environment")
            };
            println!(
                "  secret {:<17} {} {state}",
                secret.provider.label(),
                secret.variable
            );
        }
    }
}
