//! Rendering for `locdev subdomain …` and `locdev route`.

use locdev_core::model::ProjectView;
use locdev_core::subdomains::{HostExplain, SubdomainTarget};
use locdev_core::transport::{TransportPlan, TransportState, TransportSupport};

use super::{Output, Style};

impl Output {
    pub fn subdomains(&self, view: &ProjectView) {
        let p = &view.project;
        if self.json {
            self.print_json(&p.subdomains);
            return;
        }
        let domain = &p.domain;
        println!(
            "{:<32} {}",
            format!("*.{domain}"),
            if p.subdomains.wildcard {
                self.paint(Style::Green, "the site (wildcard on)")
            } else {
                self.paint(Style::Dim, "not routed (wildcard off)")
            }
        );
        for rule in &p.subdomains.rules {
            let target = match &rule.target {
                SubdomainTarget::Site => "the site".to_string(),
                SubdomainTarget::Port { port } => format!("127.0.0.1:{port}"),
                SubdomainTarget::Process { id } => match p.processes.get(id).and_then(|x| x.port) {
                    Some(port) => format!("the {id} process (:{port})"),
                    None => format!("the {id} process (no port yet)"),
                },
            };
            println!("{:<32} {target}", format!("{}.{domain}", rule.pattern));
        }
        if p.subdomains.rules.is_empty() {
            println!("{}", self.paint(Style::Dim, "No rules. `locdev subdomain add api --port 9000` sends one subdomain elsewhere."));
        }
    }

    /// The transport's state and, with `changes`, what setup would write.
    pub fn transport(&self, domain: &str, plan: &TransportPlan, changes: bool) {
        if self.json {
            self.print_json(plan);
            return;
        }
        let state = match (plan.support, plan.state) {
            (TransportSupport::Native, _) => {
                self.paint(Style::Green, "routes by host itself, nothing to add")
            }
            (TransportSupport::Unsupported, _) => {
                self.paint(Style::Yellow, "can't route its own subdomains")
            }
            (_, TransportState::Ready) => self.paint(Style::Green, "answers its subdomains"),
            (_, TransportState::Partial) => self.paint(Style::Yellow, "not finished"),
            (_, TransportState::None) => self.paint(Style::Dim, "not set up"),
        };
        println!("{}: {state}", self.paint(Style::Bold, &plan.framework));
        if let Some(note) = &plan.note {
            println!("  {note}");
        }
        if let (Some(docs), TransportSupport::Native) = (&plan.docs, plan.support) {
            println!("  {}", self.paint(Style::Dim, docs));
        }
        self.transport_routes(domain, plan);
        if changes {
            for file in &plan.files {
                match &file.diff {
                    None if file.library => {
                        println!("  {} {}", self.paint(Style::Green, "new "), file.path)
                    }
                    None => {
                        println!("  {} {}", self.paint(Style::Green, "new "), file.path);
                        for line in file.content.lines() {
                            println!("         {}", self.paint(Style::Dim, line));
                        }
                    }
                    Some(diff) => {
                        println!("  {} {}", self.paint(Style::Yellow, "edit"), file.path);
                        for line in diff.lines() {
                            println!("         {}", self.paint(Style::Dim, line));
                        }
                    }
                }
            }
        }
        self.transport_todo(plan);
        let fits = !matches!(
            plan.support,
            TransportSupport::Native | TransportSupport::Unsupported
        );
        if plan.config.routes.is_empty() && fits {
            let routes: Vec<String> = plan
                .suggested
                .iter()
                .map(|(sub, path)| format!("--route {sub}={path}"))
                .collect();
            println!(
                "  Try `locdev subdomain setup {}`.",
                if routes.is_empty() {
                    "--route admin=/admin".into()
                } else {
                    routes.join(" ")
                }
            );
        }
    }

    fn transport_routes(&self, domain: &str, plan: &TransportPlan) {
        for (pattern, path) in &plan.config.routes {
            println!("  {:<32} {path}", format!("{pattern}.{domain}"));
        }
        if !plan.config.domains.is_empty() {
            let domains = plan.config.domains.join(", ");
            println!("  {:<32} {domains}", "in production");
        }
    }

    /// What is left for the user, and what to know.
    fn transport_todo(&self, plan: &TransportPlan) {
        for step in &plan.steps {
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
        for warning in &plan.warnings {
            println!("  {} {warning}", self.paint(Style::Yellow, "note"));
        }
    }

    pub fn transport_written(&self, domain: &str, plan: &TransportPlan) {
        if self.json {
            self.print_json(plan);
            return;
        }
        if plan.state == TransportState::Ready {
            println!(
                "{} Commit the files: production uses them too.",
                self.paint(Style::Green, "Written.")
            );
        } else {
            println!(
                "{} One edit is left:",
                self.paint(Style::Yellow, "Written.")
            );
            self.transport_todo(plan);
        }
        if let Some(sub) = plan.config.routes.keys().find(|p| !p.contains('*')) {
            println!(
                "Try http://{sub}.{domain} (restart the dev server if it doesn't notice the files)."
            );
        }
    }

    pub fn host_explain(&self, e: &HostExplain) {
        if self.json {
            self.print_json(e);
            return;
        }
        let ok = |good: bool| {
            if good {
                self.paint(Style::Green, "ok  ")
            } else {
                self.paint(Style::Red, "fail")
            }
        };
        println!("{}", self.paint(Style::Bold, &e.host));

        let local = e.dns.answers.iter().any(|a| a == "127.0.0.1" || a == "::1");
        let dns = match (&e.dns.error, e.dns.via_locdev) {
            (Some(error), _) => format!("doesn't resolve: {error}"),
            (None, Some(true)) => {
                format!("{} through LocDev's DNS server", e.dns.answers.join(", "))
            }
            (None, _) if local => format!(
                "{} (not through LocDev's DNS; another tool or the hosts file answers)",
                e.dns.answers.join(", ")
            ),
            (None, _) => format!("{}: not this machine", e.dns.answers.join(", ")),
        };
        println!("  {} dns    {dns}", ok(local));

        let r = &e.route;
        let route = match (&r.problem, &r.site) {
            (Some(problem), _) => problem.clone(),
            (None, Some(site)) => {
                let rule = r
                    .rule
                    .as_deref()
                    .map(|p| format!(" (rule {p})"))
                    .unwrap_or_default();
                // A port target already says its port.
                let port = r
                    .port
                    .filter(|_| !r.target.starts_with("port "))
                    .map(|p| format!(" on 127.0.0.1:{p}"))
                    .unwrap_or_default();
                format!("{site}: {}{port}{rule}", r.target)
            }
            (None, None) => r.target.clone(),
        };
        println!("  {} route  {route}", ok(r.problem.is_none()));
        if r.reachable == Some(false) {
            println!(
                "  {} server nothing answers on that port right now",
                self.paint(Style::Yellow, "warn")
            );
        }

        let https = match e.tls.https_port {
            Some(port) => format!(
                "served on :{port}, certificate for {}",
                e.tls.names.join(", ")
            ),
            None => "HTTPS is off".to_string(),
        };
        println!(
            "  {} https  {https}{}",
            ok(e.tls.https_port.is_some()),
            if e.tls.trusted {
                ""
            } else {
                " (CA not trusted: `locdev tls trust`)"
            }
        );
    }
}
