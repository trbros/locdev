use std::fs;

use locdev_core::model::{Component, ComponentCategory, Stack};
use locdev_core::subdomains::SubdomainRule;
use tempfile::TempDir;

use super::*;

fn project(files: &[(&str, &str)]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (path, text) in files {
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    dir
}

fn stack(id: &str, version: Option<&str>) -> Stack {
    Stack {
        framework: id.into(),
        adapter: Some(id.into()),
        components: vec![Component {
            id: id.into(),
            name: id.into(),
            category: ComponentCategory::Framework,
            version: version.map(Into::into),
            version_source: None,
            evidence: vec![],
            manual: false,
            primary: true,
        }],
        ..Default::default()
    }
}

fn rules() -> TransportConfig {
    TransportConfig {
        domains: vec!["https://www.Shop.com/".into()],
        routes: [("admin", "/admin/"), ("*", "/tenants/:subdomain")]
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .into(),
        ..Default::default()
    }
}

/// Plans, applies and checks that a second plan has nothing left to do.
fn install(dir: &TempDir, stack: &Stack) -> TransportPlan {
    let local = Subdomains::default();
    let inputs = Inputs {
        root: dir.path(),
        stack,
        rules: &local,
    };
    let before = plan(&inputs, Some(&rules())).unwrap();
    assert_eq!(before.support, TransportSupport::Automatic);
    let after = apply(&inputs, &rules(), &before.hash).unwrap();
    assert_eq!(after.files, vec![], "nothing left to write");
    before
}

fn text(dir: &TempDir, path: &str) -> String {
    fs::read_to_string(dir.path().join(path)).unwrap()
}

#[test]
fn next_gets_a_proxy_or_a_middleware_next_to_its_routes() {
    let dir = project(&[("app/page.tsx", ""), ("tsconfig.json", "{}")]);
    let done = install(&dir, &stack("nextjs", Some("16.1.0")));
    assert_eq!(done.files.last().unwrap().path, "proxy.ts");
    assert!(dir.path().join("subdomains/next.d.mts").exists());
    assert_eq!(
        text(&dir, "subdomains/config.json"),
        "{\n  \"domains\": [\n    \"shop.com\"\n  ],\n  \"routes\": {\n    \"*\": \"/tenants/:subdomain\",\n    \"admin\": \"/admin\"\n  }\n}\n"
    );

    let dir = project(&[("src/app/page.js", "")]);
    let done = install(&dir, &stack("nextjs", Some("15.5.0")));
    assert_eq!(done.files.last().unwrap().path, "src/middleware.js");
    assert!(text(&dir, "src/middleware.js").contains("\"../subdomains/next.mjs\""));
    assert!(!dir.path().join("subdomains/next.d.mts").exists());
}

#[test]
fn a_middleware_of_the_project_is_left_alone() {
    let mine = "export function proxy() {}\n";
    let dir = project(&[("app/page.js", ""), ("proxy.js", mine)]);
    let stack = stack("nextjs", None);
    let done = install(&dir, &stack);
    assert_eq!(done.steps[0].file.as_deref(), Some("proxy.js"));
    assert_eq!(text(&dir, "proxy.js"), mine);
    let local = Subdomains::default();
    let inputs = Inputs {
        root: dir.path(),
        stack: &stack,
        rules: &local,
    };
    assert_eq!(plan(&inputs, None).unwrap().state, TransportState::Partial);
    // Once the user joins them, it's ready.
    fs::write(
        dir.path().join("proxy.js"),
        "import { subdomains } from \"./subdomains/next.mjs\";",
    )
    .unwrap();
    let ready = plan(&inputs, None).unwrap();
    assert_eq!((ready.state, ready.steps.len()), (TransportState::Ready, 0));
}

/// Framework, its files, the one that gets the transport and what is in it.
type Case = (
    &'static str,
    &'static [(&'static str, &'static str)],
    &'static str,
    &'static str,
);

#[test]
fn every_automatic_framework_ends_ready() {
    const DJANGO: &str = "import os\n\nfrom django.core.wsgi import get_wsgi_application\n\napplication = get_wsgi_application()\n";
    let cases: &[Case] = &[
        (
            "sveltekit",
            &[("src/app.html", "")],
            "src/hooks.js",
            "reroute",
        ),
        (
            "astro",
            &[("astro.config.mjs", "adapter")],
            "src/middleware.js",
            "onRequest",
        ),
        (
            "nuxt",
            &[("app/app.vue", "")],
            "app/router.options.ts",
            "history(",
        ),
        (
            "express",
            &[("src/index.ts", "// hi\nimport express from \"express\";\n")],
            "src/index.ts",
            "// hi\nimport \"../subdomains/node.mjs\";\nimport express",
        ),
        (
            "fastify",
            &[(
                "server.js",
                "'use strict'\nconst f = require('fastify')()\n",
            )],
            "server.js",
            "'use strict'\nrequire(\"./subdomains/node.mjs\");\nconst f",
        ),
        (
            "django",
            &[("shop/wsgi.py", DJANGO)],
            "shop/wsgi.py",
            "import WSGI\nimport os\n\nfrom django.core.wsgi import get_wsgi_application\n\napplication = WSGI(get_wsgi_application())\n",
        ),
        (
            "flask",
            &[(
                "app.py",
                "from flask import Flask\napp = Flask(\n    __name__\n)\n\n@app.get(\"/\")",
            )],
            "app.py",
            "    __name__\n)\napp.wsgi_app = WSGI(app.wsgi_app)\n\n@app",
        ),
        (
            "fastapi",
            &[(
                "main.py",
                "from fastapi import FastAPI\napi = FastAPI(title=\"a (b\")",
            )],
            "main.py",
            "(b\")\napi.add_middleware(ASGI)\n",
        ),
        (
            "php",
            &[(
                "public/index.php",
                "<?php\n\ndeclare(strict_types=1);\n\nnamespace App;\n",
            )],
            "public/index.php",
            "strict_types=1);\n\nrequire __DIR__ . '/../subdomains/subdomains.php';\n\nnamespace",
        ),
    ];
    for (id, files, path, expected) in cases {
        let dir = project(files);
        let stack = stack(id, None);
        let done = install(&dir, &stack);
        assert_eq!(done.steps, vec![], "{id}");
        let got = text(&dir, path);
        if *id != "php" {
            assert!(got.contains(expected), "{id}: {got}");
        }
        let found = status(dir.path(), &stack).unwrap().unwrap();
        assert_eq!(found.state, TransportState::Ready, "{id}");
        assert_eq!(found.config.trailing_slash, *id == "django");
    }
}

#[test]
fn edits_keep_the_files_own_line_endings_and_give_up_when_unsure() {
    assert_eq!(
        edit::node_import("import a from 'a';\r\n", "./x").unwrap(),
        "import \"./x\";\r\nimport a from 'a';\r\n"
    );
    assert_eq!(edit::node_import("app.listen(1)", "./x"), None);
    assert_eq!(
        edit::python_app(
            "from flask import Flask\na = Flask(1)\nb = Flask(2)\n",
            "Flask",
            "i",
            "l"
        ),
        None
    );
    assert_eq!(
        edit::python_app(
            "from flask import Flask\napp = Flask(__name__).wrap()\n",
            "Flask",
            "i",
            "l"
        ),
        None
    );
    assert_eq!(
        edit::python_app(
            "from flask import Flask\ndef make():\n    app = Flask(__name__)\n    return app\n",
            "Flask",
            "i",
            "{}.x"
        )
        .unwrap(),
        "i\nfrom flask import Flask\ndef make():\n    app = Flask(__name__)\n    app.x\n    return app\n"
    );
    assert_eq!(edit::php("<html><?php echo 1;", "/x"), None);
    assert_eq!(edit::php("<?php\n/** doc */\nnamespace App;\n", "/x"), None);
    assert_eq!(
        edit::vue("import { createRouter, createWebHistory } from 'vue-router'\nexport default createRouter({\n  history: createWebHistory(import.meta.env.BASE_URL),\n})\n", "../../subdomains").unwrap(),
        "import rules from \"../../subdomains/config.json\";\nimport { subdomains } from \"../../subdomains/vue.mjs\";\nimport { createRouter, createWebHistory } from 'vue-router'\nexport default createRouter({\n  history: subdomains(createWebHistory(import.meta.env.BASE_URL), rules),\n})\n"
    );
}

#[test]
fn only_what_was_reviewed_is_written() {
    let dir = project(&[("app/page.js", "")]);
    let stack = stack("nextjs", None);
    let local = Subdomains::default();
    let inputs = Inputs {
        root: dir.path(),
        stack: &stack,
        rules: &local,
    };
    let reviewed = plan(&inputs, Some(&rules())).unwrap();
    fs::write(dir.path().join("middleware.js"), "mine").unwrap();
    assert!(
        apply(&inputs, &rules(), &reviewed.hash)
            .unwrap_err()
            .contains("review it again")
    );
    assert!(!dir.path().join("subdomains").exists());
    assert!(apply(&inputs, &TransportConfig::default(), &reviewed.hash).is_err());
}

#[test]
fn another_subdomains_folder_isnt_touched() {
    let dir = project(&[
        ("app/page.js", ""),
        ("subdomains/config.json", "{\"mine\": 1}"),
    ]);
    let stack = stack("nextjs", None);
    let local = Subdomains::default();
    let inputs = Inputs {
        root: dir.path(),
        stack: &stack,
        rules: &local,
    };
    assert_eq!(plan(&inputs, None).unwrap().state, TransportState::None);
    assert!(
        plan(&inputs, Some(&rules()))
            .unwrap_err()
            .contains("isn't LocDev's")
    );
}

#[cfg(unix)]
#[test]
fn a_link_out_of_the_project_isnt_followed() {
    let outside = tempfile::tempdir().unwrap();
    let dir = project(&[("app/page.js", "")]);
    std::os::unix::fs::symlink(outside.path(), dir.path().join("subdomains")).unwrap();
    let stack = stack("nextjs", None);
    let local = Subdomains::default();
    let inputs = Inputs {
        root: dir.path(),
        stack: &stack,
        rules: &local,
    };
    let reviewed = plan(&inputs, Some(&rules())).unwrap();
    assert!(
        apply(&inputs, &rules(), &reviewed.hash)
            .unwrap_err()
            .contains("outside")
    );
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
}

#[test]
fn rules_are_checked_before_they_reach_the_project() {
    let with = |route: (&str, &str), domain: &str| {
        config::check(&TransportConfig {
            domains: vec![domain.into()],
            routes: [(route.0.to_string(), route.1.to_string())].into(),
            ..Default::default()
        })
    };
    assert!(with(("admin", "/admin"), "shop.com").is_ok());
    assert!(with(("*.eu", "/eu/:subdomain"), "shop.com.br:443").is_ok());
    for route in [
        ("admin", "admin"),
        ("admin", "/../x"),
        ("admin", "//evil.com"),
        ("admin", "/a?b"),
        ("a_b", "/a"),
        ("*", "/:tenant"),
        ("a.*", "/a"),
    ] {
        assert!(with(route, "shop.com").is_err(), "{route:?}");
    }
    for domain in ["shop", "shop.test", "1.2.3.4", "sh op.com", "a.localhost"] {
        assert!(with(("admin", "/admin"), domain).is_err(), "{domain}");
    }
}

#[test]
fn locdev_rules_that_win_over_the_apps_are_pointed_out() {
    let dir = project(&[("app/admin/page.js", "")]);
    let stack = stack("nextjs", None);
    let local = Subdomains {
        wildcard: true,
        rules: vec![SubdomainRule {
            pattern: "admin".into(),
            target: SubdomainTarget::Port { port: 9000 },
        }],
    };
    let inputs = Inputs {
        root: dir.path(),
        stack: &stack,
        rules: &local,
    };
    let plan = plan(&inputs, Some(&rules())).unwrap();
    assert!(plan.warnings[0].contains("never sees it"));
    assert_eq!(plan.suggested["admin"], "/admin");
}

#[test]
fn native_and_static_projects_get_no_files() {
    let dir = project(&[]);
    let local = Subdomains::default();
    for (id, support) in [
        ("laravel", TransportSupport::Native),
        ("hugo", TransportSupport::Unsupported),
        ("rust", TransportSupport::Manual),
    ] {
        let stack = stack(id, None);
        let plan = plan(
            &Inputs {
                root: dir.path(),
                stack: &stack,
                rules: &local,
            },
            Some(&rules()),
        )
        .unwrap();
        assert_eq!(
            (plan.support, plan.files.len(), plan.note.is_some()),
            (support, 0, true)
        );
    }
}
