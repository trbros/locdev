//! Where each framework takes the transport: the files to add, the ones to
//! edit, and what to do by hand when the place isn't certain.

use std::path::Path;

use locdev_core::transport::{TransportStep, TransportSupport as Support};

use crate::library as lib;
use crate::{Inputs, edit};

/// What a framework needs, before it is compared with what the project has.
#[derive(Default)]
pub struct Wiring {
    pub support: Option<Support>,
    pub note: Option<&'static str>,
    pub docs: Option<&'static str>,
    /// Folder of the package in the project.
    pub folder: &'static str,
    pub library: Vec<&'static [(&'static str, &'static str)]>,
    /// Files that connect it: path, current text, new text.
    pub edits: Vec<(String, Option<String>, String)>,
    pub steps: Vec<TransportStep>,
    pub warnings: Vec<&'static str>,
    pub trailing_slash: bool,
    /// The project already calls the package.
    pub connected: bool,
}

pub fn read(root: &Path, path: &str) -> Option<String> {
    let file = root.join(path);
    let small = std::fs::metadata(&file).is_ok_and(|m| m.is_file() && m.len() < 1 << 20);
    small.then(|| std::fs::read_to_string(file).ok()).flatten()
}

fn step(text: &str, file: Option<&str>, code: &str) -> TransportStep {
    TransportStep {
        text: text.into(),
        file: file.map(Into::into),
        code: Some(code.into()).filter(|c: &String| !c.is_empty()),
    }
}

fn major(version: Option<&str>) -> Option<u32> {
    let digits = version?.trim_start_matches(|c: char| !c.is_ascii_digit());
    digits.split('.').next()?.parse().ok()
}

fn native(note: &'static str, docs: &'static str) -> Wiring {
    Wiring {
        support: Some(Support::Native),
        note: Some(note),
        docs: Some(docs),
        ..Default::default()
    }
}

struct Project<'a> {
    root: &'a Path,
    typescript: bool,
}

impl Project<'_> {
    fn has(&self, path: &str) -> bool {
        self.root.join(path).exists()
    }

    fn ext(&self) -> &'static str {
        if self.typescript { "ts" } else { "js" }
    }

    /// The first of `stems` with a script extension.
    fn script(&self, stems: &[&str]) -> Option<(String, String)> {
        stems.iter().find_map(|stem| {
            ["ts", "js", "mts", "mjs"].iter().find_map(|ext| {
                let path = format!("{stem}.{ext}");
                read(self.root, &path).map(|text| (path, text))
            })
        })
    }

    /// Creates `stem`, or says how to join it with the one that is there.
    fn hook(
        &self,
        w: &mut Wiring,
        stems: &[&str],
        create: String,
        content: &str,
        calls: &str,
        join: TransportStep,
    ) {
        match self.script(stems) {
            Some((_, text)) if text.contains(calls) => w.connected = true,
            Some((path, _)) => w.steps.push(TransportStep {
                file: Some(path),
                ..join
            }),
            None => w.edits.push((create, None, content.into())),
        }
    }
}

const STATIC_NOTE: &str = "The site is made of ready files: nothing in it runs per request. In production, point each subdomain at its folder in the host's own settings (rewrites by host).";
const SPA_NOTE: &str = "The pages are chosen in the browser: LocDev adds the rules and a function that says which subdomain it is, and the app picks its routes with it.";

fn next(p: &Project, version: Option<&str>) -> Wiring {
    let src = !p.has("app") && !p.has("pages") && (p.has("src/app") || p.has("src/pages"));
    let modern = major(version).is_none_or(|v| v >= 16);
    let name = if modern { "proxy" } else { "middleware" };
    let (dir, up) = if src { ("src/", "../") } else { ("", "./") };
    let mut w = Wiring {
        folder: "subdomains",
        library: vec![lib::CORE, lib::NEXT],
        docs: Some("https://nextjs.org/docs/app/api-reference/file-conventions/proxy"),
        ..Default::default()
    };
    let content = format!(
        r#"import {{ NextResponse }} from "next/server";

import rules from "{up}subdomains/config.json";
import {{ subdomains }} from "{up}subdomains/next.mjs";

export const {name} = subdomains(rules, NextResponse);

export const config = {{
  // Everything but Next's own files.
  matcher: ["/((?!_next/static|_next/image).*)"],
}};
"#
    );
    let join = step(
        "Return the transport's response where the file lets the request through (`NextResponse.next()`). The matcher has to cover the subdomains' pages.",
        None,
        &format!(
            r#"import rules from "{up}subdomains/config.json";
import {{ subdomains }} from "{up}subdomains/next.mjs";

// instead of: return NextResponse.next();
return subdomains(rules, NextResponse)(request);"#
        ),
    );
    p.hook(
        &mut w,
        &["proxy", "src/proxy", "middleware", "src/middleware"],
        format!("{dir}{name}.{}", p.ext()),
        &content,
        "subdomains/next",
        join,
    );
    let exports = ["ts", "js", "mjs"]
        .iter()
        .filter_map(|ext| read(p.root, &format!("next.config.{ext}")))
        .any(|c| c.contains("output: \"export\"") || c.contains("output: 'export'"));
    if exports {
        w.warnings.push("`output: \"export\"` makes a static site, and Next.js runs no proxy in it: in production the subdomains need rewrites in the host's settings.");
    }
    w
}

fn sveltekit(p: &Project) -> Wiring {
    let mut w = Wiring {
        // Vite only serves the browser what is under src.
        folder: "src/subdomains",
        library: vec![lib::CORE, lib::SVELTEKIT],
        docs: Some("https://svelte.dev/docs/kit/hooks#Universal-hooks-reroute"),
        warnings: vec![
            "In production, let SvelteKit see the real host: with adapter-node, leave ORIGIN unset and use PROTOCOL_HEADER and HOST_HEADER.",
        ],
        ..Default::default()
    };
    p.hook(
        &mut w,
        &["src/hooks", "src/hooks/index"],
        format!("src/hooks.{}", p.ext()),
        r#"import rules from "./subdomains/config.json";
import { subdomains } from "./subdomains/sveltekit.mjs";

export const reroute = subdomains(rules);
"#,
        "subdomains/sveltekit",
        step(
            "Export the transport's `reroute`. If the file already has one, call it with the path the transport returns.",
            None,
            r#"import rules from "./subdomains/config.json";
import { subdomains } from "./subdomains/sveltekit.mjs";

export const reroute = subdomains(rules);"#,
        ),
    );
    w
}

fn astro(p: &Project) -> Wiring {
    let mut w = Wiring {
        folder: "subdomains",
        library: vec![lib::CORE, lib::ASTRO],
        docs: Some("https://docs.astro.build/en/guides/middleware/"),
        ..Default::default()
    };
    p.hook(
        &mut w,
        &["src/middleware", "src/middleware/index"],
        format!("src/middleware.{}", p.ext()),
        r#"import rules from "../subdomains/config.json";
import { subdomains } from "../subdomains/astro.mjs";

export const onRequest = subdomains(rules);
"#,
        "subdomains/astro",
        step(
            "Put the transport first with Astro's `sequence`.",
            None,
            r#"import { sequence } from "astro:middleware";
import rules from "../subdomains/config.json";
import { subdomains } from "../subdomains/astro.mjs";

export const onRequest = sequence(subdomains(rules), yours);"#,
        ),
    );
    let on_demand = ["mjs", "ts", "js", "mts"]
        .iter()
        .filter_map(|ext| read(p.root, &format!("astro.config.{ext}")))
        .any(|c| c.contains("adapter"));
    if !on_demand {
        w.warnings.push("Astro builds static pages here, and those have no request to read. Add an adapter and `output: \"server\"` (or `export const prerender = false` on the subdomains' pages).");
    }
    w
}

fn nuxt(p: &Project, version: Option<&str>) -> Wiring {
    if major(version).is_some_and(|v| v >= 5) {
        return Wiring {
            support: Some(Support::Manual),
            note: Some(
                "LocDev's transport was made for Nuxt 3 and 4 and wasn't tested with this version.",
            ),
            folder: "subdomains",
            library: vec![lib::CORE],
            ..Default::default()
        };
    }
    let dir = if p.has("app/pages")
        || p.has("app/app.vue")
        || !p.has("pages") && !p.has("app.vue") && p.has("app")
    {
        "app/"
    } else {
        ""
    };
    let mut w = Wiring {
        folder: "subdomains",
        library: vec![lib::CORE, lib::VUE, lib::NUXT],
        docs: Some("https://nuxt.com/docs/guide/recipes/custom-routing#router-options"),
        ..Default::default()
    };
    let plugin = "server/plugins/subdomains.ts";
    if !p.has(plugin) {
        w.edits.push((
            plugin.into(),
            None,
            r#"import rules from "~~/subdomains/config.json";
import { subdomains } from "~~/subdomains/nuxt.mjs";

export default subdomains(rules);
"#
            .into(),
        ));
    }
    p.hook(
        &mut w,
        &[&format!("{dir}router.options")],
        format!("{dir}router.options.ts"),
        r#"import { createWebHistory } from "vue-router";

import rules from "~~/subdomains/config.json";
import { history } from "~~/subdomains/nuxt.mjs";

export default {
  // The address bar keeps the short path; the server already routed the long one.
  history: (base: string) => (import.meta.client ? history(createWebHistory(base), rules) : null),
};
"#,
        "subdomains/nuxt",
        step(
            "Add the transport's `history` to the router options.",
            None,
            r#"import { createWebHistory } from "vue-router";
import rules from "~~/subdomains/config.json";
import { history } from "~~/subdomains/nuxt.mjs";

history: (base: string) => (import.meta.client ? history(createWebHistory(base), rules) : null),"#,
        ),
    );
    w.connected &= p.has(plugin);
    w
}

fn vue(p: &Project) -> Wiring {
    let mut w = Wiring {
        folder: "subdomains",
        library: vec![lib::CORE, lib::VUE],
        docs: Some("https://router.vuejs.org/guide/essentials/history-mode.html"),
        warnings: vec![
            "In production the host has to answer every subdomain with the same index.html.",
        ],
        ..Default::default()
    };
    let code = r#"import rules from "../../subdomains/config.json";
import { subdomains } from "../../subdomains/vue.mjs";

createRouter({ history: subdomains(createWebHistory(), rules), routes });"#;
    let text = "Wrap the router's history with the transport.";
    match p.script(&["src/router/index", "src/router", "src/main"]) {
        Some((_, text)) if text.contains("subdomains/vue") => w.connected = true,
        Some((path, before)) => {
            let folder = if path.starts_with("src/router/") {
                "../../subdomains"
            } else {
                "../subdomains"
            };
            match edit::vue(&before, folder) {
                Some(after) => w.edits.push((path, Some(before), after)),
                None => w.steps.push(step(text, Some(&path), code)),
            }
        }
        None => w.steps.push(step(text, None, code)),
    }
    w
}

fn node(p: &Project) -> Wiring {
    let mut w = Wiring {
        folder: "subdomains",
        library: vec![lib::CORE, lib::NODE],
        warnings: vec![
            "Deploy the `subdomains` folder with the server: it is read when the server starts.",
        ],
        ..Default::default()
    };
    let main = read(p.root, "package.json")
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| {
            v["main"]
                .as_str()
                .map(|m| m.trim_start_matches("./").to_string())
        })
        // A compiled file isn't the one to edit.
        .filter(|m| !m.starts_with("dist") && !m.starts_with("build") && !m.contains(".."));
    let entry = main
        .and_then(|m| read(p.root, &m).map(|t| (m, t)))
        .or_else(|| {
            p.script(&[
                "src/main",
                "src/server",
                "src/index",
                "src/app",
                "server",
                "index",
                "app",
                "main",
                "server/index",
            ])
        });
    let text = "Import the transport in the file that starts the server.";
    match entry {
        Some((_, text)) if text.contains("subdomains/node") => w.connected = true,
        Some((path, before)) => {
            let up = "../".repeat(path.matches('/').count());
            let from = format!(
                "{}subdomains/node.mjs",
                if up.is_empty() { "./" } else { &up }
            );
            match edit::node_import(&before, &from) {
                Some(after) => w.edits.push((path, Some(before), after)),
                None => w
                    .steps
                    .push(step(text, Some(&path), &format!("import \"{from}\";"))),
            }
        }
        None => w
            .steps
            .push(step(text, None, "import \"./subdomains/node.mjs\";")),
    }
    w
}

fn fetch(p: &Project) -> Wiring {
    let mut w = Wiring {
        folder: "subdomains",
        library: vec![lib::CORE, lib::FETCH],
        ..Default::default()
    };
    let entry = p.script(&[
        "src/index",
        "index",
        "src/server",
        "server",
        "src/main",
        "main",
        "src/app",
        "app",
    ]);
    if entry
        .as_ref()
        .is_some_and(|(_, t)| t.contains("subdomains/fetch"))
    {
        w.connected = true;
    } else {
        w.steps.push(step(
            "Wrap the `fetch` handler the server gets.",
            entry.as_ref().map(|(path, _)| path.as_str()),
            r#"import rules from "../subdomains/config.json";
import { subdomains } from "../subdomains/fetch.mjs";

export default { fetch: subdomains(app.fetch, rules) };"#,
        ));
    }
    w
}

fn spa(p: &Project) -> Wiring {
    let mut w = Wiring {
        support: Some(Support::Manual),
        note: Some(SPA_NOTE),
        folder: "subdomains",
        library: vec![lib::CORE],
        ..Default::default()
    };
    let entry = p.script(&["src/main", "src/index", "src/App"]);
    w.steps.push(step(
        "Choose the routes by subdomain.",
        entry.as_ref().map(|(path, _)| path.as_str()),
        r#"import rules from "../subdomains/config.json";
import { subdomainOf } from "../subdomains/core.mjs";

const subdomain = subdomainOf(location.host, rules.domains);
const routes = subdomain === "admin" ? adminRoutes : siteRoutes;"#,
    ));
    w
}

fn python(p: &Project, id: &str) -> Wiring {
    let mut w = Wiring {
        folder: "subdomains",
        library: vec![lib::PYTHON],
        ..Default::default()
    };
    let has = ["requirements.txt", "pyproject.toml", "Pipfile"]
        .iter()
        .filter_map(|f| read(p.root, f))
        .any(|t| t.contains("django-hosts") || t.contains("django-subdomains"));
    if has {
        return native(
            "The project already has a package that routes by host.",
            "https://django-hosts.readthedocs.io",
        );
    }
    if id == "django" {
        w.trailing_slash = true;
        w.warnings = vec![
            "Production needs the subdomains in ALLOWED_HOSTS: a leading dot (`.shop.com`) covers them all.",
        ];
        let mut dirs: Vec<String> = std::fs::read_dir(p.root)
            .map(|d| {
                d.flatten()
                    .filter(|e| e.path().is_dir())
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        dirs.sort();
        let mut any = false;
        let mut done = true;
        for (file, class) in [("wsgi.py", "WSGI"), ("asgi.py", "ASGI")] {
            for dir in &dirs {
                let path = format!("{dir}/{file}");
                let Some(before) = read(p.root, &path) else {
                    continue;
                };
                any = true;
                if before.contains("from subdomains import") {
                    continue;
                }
                done = false;
                match edit::django(&before, class) {
                    Some(after) => w.edits.push((path, Some(before), after)),
                    None => w.steps.push(step(
                        "Wrap `application` at the end of the file.",
                        Some(&path),
                        &format!(
                            "from subdomains import {class}\n\napplication = {class}(application)"
                        ),
                    )),
                }
            }
        }
        if !any {
            w.steps.push(step(
                "Wrap `application` in the project's wsgi.py (and asgi.py).",
                None,
                "from subdomains import WSGI\n\napplication = WSGI(application)",
            ));
        }
        w.connected = any && done;
        return w;
    }
    let (class, import, line) = if id == "flask" {
        (
            "Flask",
            "from subdomains import WSGI",
            "{}.wsgi_app = WSGI({}.wsgi_app)",
        )
    } else {
        (
            "FastAPI",
            "from subdomains import ASGI",
            "{}.add_middleware(ASGI)",
        )
    };
    let files = [
        "app.py",
        "main.py",
        "wsgi.py",
        "asgi.py",
        "server.py",
        "app/__init__.py",
        "app/main.py",
        "app/app.py",
        "src/app.py",
        "src/main.py",
    ];
    let texts: Vec<(&str, String)> = files
        .iter()
        .filter_map(|f| read(p.root, f).map(|t| (*f, t)))
        .collect();
    if texts
        .iter()
        .any(|(_, t)| t.contains("from subdomains import"))
    {
        w.connected = true;
        return w;
    }
    let edit = texts.iter().find_map(|(path, before)| {
        edit::python_app(before, class, import, line)
            .map(|after| (path.to_string(), Some(before.clone()), after))
    });
    match edit {
        Some(edit) => w.edits.push(edit),
        None => w.steps.push(step(
            "Add the middleware right after the app is created.",
            None,
            &format!("{import}\n\n{}", line.replace("{}", "app")),
        )),
    }
    w
}

fn php(p: &Project) -> Wiring {
    let mut w = Wiring {
        folder: "subdomains",
        library: vec![lib::PHP],
        note: Some(
            "The front controller gets the new address in `$_SERVER['REQUEST_URI']`. Pages that are files of their own (`users.php`) aren't routed by it.",
        ),
        ..Default::default()
    };
    let front = ["public/index.php", "web/index.php", "index.php"]
        .iter()
        .find_map(|f| read(p.root, f).map(|t| (*f, t)));
    let text = "Add this as the front controller's first line.";
    match front {
        Some((_, text)) if text.contains("subdomains/subdomains.php") => w.connected = true,
        Some((path, before)) => {
            let from = if path.contains('/') {
                "/../subdomains/subdomains.php"
            } else {
                "/subdomains/subdomains.php"
            };
            match edit::php(&before, from) {
                Some(after) => w.edits.push((path.into(), Some(before), after)),
                None => w.steps.push(step(
                    text,
                    Some(path),
                    &format!("require __DIR__ . '{from}';"),
                )),
            }
        }
        None => w.steps.push(step(
            text,
            None,
            "require __DIR__ . '/../subdomains/subdomains.php';",
        )),
    }
    w
}

fn manual(note: &'static str, docs: Option<&'static str>) -> Wiring {
    Wiring {
        support: Some(Support::Manual),
        note: Some(note),
        docs,
        ..Default::default()
    }
}

pub fn wiring(inputs: &Inputs) -> Wiring {
    let components = &inputs.stack.components;
    let has = |id: &str| components.iter().any(|c| c.id == id);
    let version = |id: &str| {
        components
            .iter()
            .find(|c| c.id == id)
            .and_then(|c| c.version.as_deref())
    };
    let p = Project {
        root: inputs.root,
        typescript: inputs.root.join("tsconfig.json").exists(),
    };
    let deps = read(inputs.root, "package.json").unwrap_or_default();
    let dep = |name: &str| deps.contains(&format!("\"{name}\""));
    match id(inputs) {
        "laravel" => native(
            "Laravel routes by host: `Route::domain('admin.'.config('app.domain'))->group(…)`, which also takes a variable subdomain.",
            "https://laravel.com/docs/routing#route-group-subdomain-routing",
        ),
        "rails" => native(
            "Rails routes by host: `constraints subdomain: \"admin\" do … end`.",
            "https://guides.rubyonrails.org/routing.html#request-based-constraints",
        ),
        "wordpress" => native(
            "WordPress does it with a multisite network in subdomain mode.",
            "https://developer.wordpress.org/advanced-administration/multisite/create-network/",
        ),
        "dotnet" => native(
            "ASP.NET Core routes by host: `RequireHost(\"admin.shop.com\")` or `[Host]`.",
            "https://learn.microsoft.com/aspnet/core/fundamentals/routing#host-matching-in-routes-with-requirehost",
        ),
        "go" => native(
            "Go's `http.ServeMux` takes a host in the pattern: `mux.Handle(\"admin.shop.com/\", admin)`.",
            "https://pkg.go.dev/net/http#hdr-Patterns-ServeMux",
        ),
        "nextjs" => next(&p, version("nextjs")),
        "sveltekit" => sveltekit(&p),
        "astro" => astro(&p),
        "nuxt" => nuxt(&p, version("nuxt")),
        "express" | "fastify" | "nestjs" | "nodejs" => node(&p),
        "hono" if dep("@hono/node-server") => node(&p),
        "hono" | "elysia" | "bun" | "deno" => fetch(&p),
        id @ ("django" | "flask" | "fastapi") => python(&p, id),
        "php"
            if read(inputs.root, "composer.json")
                .is_some_and(|c| c.contains("symfony/framework-bundle")) =>
        {
            native(
                "Symfony routes by host: `#[Route('/', host: 'admin.shop.com')]`, which also takes a variable subdomain.",
                "https://symfony.com/doc/current/routing.html#sub-domain-routing",
            )
        }
        "php" => php(&p),
        "remix" | "solid-start" | "qwik" | "redwood" => manual(
            "The browser half of this framework routes by the address it sees, so a rewrite on the server would make the two disagree. Read the `Host` header in the root loader and choose what to show there.",
            None,
        ),
        "gatsby" | "hugo" | "html" => Wiring {
            support: Some(Support::Unsupported),
            note: Some(STATIC_NOTE),
            ..Default::default()
        },
        _ if has("vue") && dep("vue-router") => vue(&p),
        "vite" | "react" | "vue" | "svelte" | "angular" | "ember" => spa(&p),
        _ => manual(
            "LocDev has no transport for this stack. The app gets the subdomain in the `Host` header, here and in production: route by it.",
            None,
        ),
    }
}

/// The framework that answers the requests.
pub fn id<'a>(inputs: &'a Inputs) -> &'a str {
    let stack = inputs.stack;
    let known = stack
        .components
        .iter()
        .find(|c| c.primary)
        .map(|c| c.id.as_str());
    stack.adapter.as_deref().or(known).unwrap_or_default()
}
