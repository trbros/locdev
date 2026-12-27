//! Rendering for `locdev deps search` and `locdev deps add`.

use locdev_core::packages::{Downloads, InstallPlan, PackageSearch, Period, SignalLevel};

use super::{Output, Style, truncate};

fn downloads(d: Downloads) -> String {
    let count = match d.count {
        n if n >= 1_000_000 => format!("{:.1}M", n as f64 / 1e6),
        n if n >= 1_000 => format!("{:.1}k", n as f64 / 1e3),
        n => n.to_string(),
    };
    let period = match d.period {
        Period::Week => "/week",
        Period::Month => "/month",
        Period::Quarter => "/90 days",
        Period::Total => " in total",
    };
    format!("{count}{period}")
}

impl Output {
    pub fn package_search(&self, found: &PackageSearch) {
        if self.json {
            self.print_json(found);
            return;
        }
        let label = found.registry.label();
        if found.hits.is_empty() {
            println!("Nothing found in {label}.");
            if !found.registry.searchable() {
                println!("{label} has no search: type the package's exact name.");
            }
            return;
        }
        for hit in &found.hits {
            let mut facts = Vec::new();
            facts.extend((!hit.version.is_empty()).then(|| hit.version.clone()));
            facts.extend(hit.downloads.map(downloads));
            facts.extend(hit.installed.then(|| "installed".to_string()));
            println!(
                "{}  {}",
                self.paint(Style::Bold, &hit.name),
                self.paint(Style::Dim, &facts.join("  "))
            );
            if !hit.description.is_empty() {
                println!("    {}", truncate(&hit.description, 100));
            }
            println!("    {}", self.paint(Style::Cyan, &hit.page));
        }
        println!("\n`locdev deps add <name>` shows where one comes from before installing it.");
    }

    pub fn install_plan(&self, plan: &InstallPlan) {
        if self.json {
            self.print_json(plan);
            return;
        }
        for package in &plan.packages {
            println!(
                "{} {}  {}",
                self.paint(Style::Bold, &package.name),
                package.version,
                self.paint(
                    Style::Dim,
                    package.license.as_deref().unwrap_or("no license")
                )
            );
            let source = package.repository.as_ref().unwrap_or(&package.page);
            println!("    {}", self.paint(Style::Cyan, source));
            for signal in &package.signals {
                let mark = match signal.level {
                    SignalLevel::Good => self.paint(Style::Green, "ok  "),
                    SignalLevel::Info => self.paint(Style::Dim, "info"),
                    SignalLevel::Warning => self.paint(Style::Yellow, "warn"),
                    SignalLevel::Blocked => self.paint(Style::Red, "stop"),
                };
                println!("    {mark} {}", signal.text);
            }
            for advisory in &package.advisories {
                println!(
                    "    {} {} {}",
                    self.paint(Style::Red, "vulnerable"),
                    advisory.id,
                    advisory.summary
                );
            }
        }
        for warning in &plan.warnings {
            println!("{}", self.paint(Style::Yellow, &format!("! {warning}")));
        }
        println!(
            "\n{}",
            self.paint(Style::Dim, "will run, in the site's folder:")
        );
        for command in &plan.commands {
            println!("  {} {}", self.paint(Style::Cyan, "$"), command.join(" "));
        }
        println!(
            "{}",
            self.paint(Style::Dim, &format!("files: {}", plan.files.join(", ")))
        );
    }
}
