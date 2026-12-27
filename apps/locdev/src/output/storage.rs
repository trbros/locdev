//! Rendering for `locdev storage …`, and for code LocDev adds to a project.

use locdev_core::storage::{StoragePage, StoragePlan, StorageRequest, StorageSite, StorageStatus};
use locdev_core::transport::{TransportFile, TransportStep};

use super::mail::{size, when};
use super::{Output, Style};

impl Output {
    /// The files of a plan: LocDev's own by name, the project's in full.
    pub(super) fn code_files(&self, files: &[TransportFile]) {
        for file in files {
            let (style, verb) = match file.diff {
                Some(_) => (Style::Yellow, "edit"),
                None => (Style::Green, "new "),
            };
            println!("  {} {}", self.paint(style, verb), file.path);
            let text = match &file.diff {
                Some(diff) => diff,
                None if file.library => continue,
                None => &file.content,
            };
            for line in text.lines() {
                println!("         {}", self.paint(Style::Dim, line));
            }
        }
    }

    /// What a plan leaves to the user.
    pub(super) fn code_steps(&self, steps: &[TransportStep]) {
        for step in steps {
            let file = step
                .file
                .as_deref()
                .map(|f| format!("{f}: "))
                .unwrap_or_default();
            println!(
                "  {} {file}{}",
                self.paint(Style::Yellow, "todo"),
                step.text
            );
            for line in step.code.iter().flat_map(|c| c.lines()) {
                println!("         {line}");
            }
        }
    }

    pub fn storage_status(&self, status: &StorageStatus) {
        if self.json {
            self.print_json(status);
            return;
        }
        match (status.port, &status.error) {
            (Some(port), _) => println!("local storage  http://127.0.0.1:{port}"),
            (None, Some(error)) => {
                println!("local storage  {}", self.paint(Style::Red, error));
            }
            (None, None) => println!("local storage  off in config.toml"),
        }
        for c in &status.connections {
            println!(
                "{:<14} {}  {}",
                c.id,
                c.provider.label(),
                self.paint(Style::Dim, &c.region)
            );
        }
        let on: Vec<&StorageSite> = status
            .sites
            .iter()
            .filter(|s| s.settings.is_some())
            .collect();
        if on.is_empty() {
            println!("\nNo site uses storage yet: `locdev storage use local <site>`.");
        }
        for site in on {
            println!();
            self.storage_site_lines(site);
        }
    }

    fn storage_site_lines(&self, site: &StorageSite) {
        let Some(settings) = &site.settings else {
            println!("{}: storage is off", self.paint(Style::Bold, &site.name));
            return;
        };
        println!(
            "{}: bucket {} at {}",
            self.paint(Style::Bold, &site.name),
            settings.bucket,
            settings
                .connection
                .as_deref()
                .unwrap_or("LocDev's local storage")
        );
        if let Some(error) = &site.error {
            println!("  {} {error}", self.paint(Style::Red, "error"));
        }
        for var in &site.env {
            let value = var.value.as_deref().unwrap_or("(in the vault)");
            println!("  {}={}", var.key, self.paint(Style::Dim, value));
        }
        if !site.replaces.is_empty() {
            println!(
                "  {} replaces {} of the project's .env while LocDev runs the site",
                self.paint(Style::Yellow, "note"),
                site.replaces.join(", ")
            );
        }
        if site.restart_needed {
            println!(
                "  {} restart {} to apply it (`locdev down`, then `locdev up`)",
                self.paint(Style::Yellow, "note"),
                site.name
            );
        }
    }

    pub fn storage_site(&self, site: &StorageSite) {
        if self.json {
            self.print_json(site);
        } else {
            self.storage_site_lines(site);
        }
    }

    pub fn storage_files(&self, page: &StoragePage) {
        if self.json {
            self.print_json(page);
            return;
        }
        for folder in &page.folders {
            println!(
                "{:>10}  {:<20}  {}",
                "",
                "",
                self.paint(Style::Blue, folder)
            );
        }
        for file in &page.files {
            println!(
                "{:>10}  {:<20}  {}",
                size(file.size),
                when(file.modified),
                file.key
            );
        }
        if page.files.is_empty() && page.folders.is_empty() {
            println!("No files here.");
        }
        if let Some(next) = &page.next {
            println!("More: --next '{next}'");
        }
    }

    pub fn storage_link(&self, url: &str) {
        if self.json {
            self.print_json(serde_json::json!({ "url": url }));
        } else {
            println!("{url}");
        }
    }

    pub fn storage_requests(&self, requests: &[StorageRequest]) {
        if self.json {
            self.print_json(requests);
            return;
        }
        if requests.is_empty() {
            println!("No requests since LocDev started.");
        }
        for r in requests {
            let style = if r.status < 400 {
                Style::Green
            } else {
                Style::Red
            };
            println!(
                "{}  {} {:<6} {}/{}{}",
                when(r.at),
                self.paint(style, &r.status.to_string()),
                r.method,
                r.bucket,
                r.key,
                if r.signed_url { "  (signed link)" } else { "" }
            );
            if let Some(error) = &r.error {
                println!("    {}", self.paint(Style::Yellow, error));
            }
        }
    }

    pub fn storage_plan(&self, plan: &StoragePlan) {
        if self.json {
            self.print_json(plan);
            return;
        }
        println!(
            "{}: {}",
            self.paint(Style::Bold, &plan.framework),
            plan.note
        );
        println!("  {}", self.paint(Style::Dim, &plan.docs));
        self.code_files(&plan.files);
        for package in &plan.packages {
            println!("  {} {package}", self.paint(Style::Cyan, "install"));
        }
        self.code_steps(&plan.steps);
    }
}
