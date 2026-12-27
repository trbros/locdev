//! The code that gives a project uploads with signed links: which official
//! packages it needs, the files LocDev adds and the lines left to the user.
//! `plan` only reads; `apply` writes the plan that was reviewed.

use std::path::Path;

use locdev_core::model::{ProjectKind, Stack};
use locdev_core::packages::Registry;
use locdev_core::storage::StoragePlan;
use locdev_core::transport::{TransportFile, TransportStep};
use locdev_inject::{file, hash, same, write};

/// In every file of the package: what tells LocDev's own from the project's.
const MARKER: &str = "@locdev/storage";

const SERVER: &str = include_str!("../../../packages/storage/js/storage.mjs");
const SERVER_TYPES: &str = include_str!("../../../packages/storage/js/storage.d.mts");
const BROWSER: &str = include_str!("../../../packages/storage/js/browser.mjs");
const BROWSER_TYPES: &str = include_str!("../../../packages/storage/js/browser.d.mts");
const PYTHON: &str = include_str!("../../../packages/storage/python/object_storage.py");
const PHP: &str = include_str!("../../../packages/storage/php/object_storage.php");
const GO: &str = include_str!("../../../packages/storage/go/storage.go");

const AWS_JS: &str = "https://docs.aws.amazon.com/sdk-for-javascript/v3/developer-guide/javascript_s3_code_examples.html";

/// What a framework needs, before it is compared with what the project has.
struct Kit {
    note: &'static str,
    docs: &'static str,
    registry: Option<Registry>,
    packages: &'static [&'static str],
    /// The package's own code: path and text.
    library: Vec<(String, &'static str)>,
    /// The upload route: path, text, and what shows it is there already.
    route: Option<(String, String)>,
    steps: Vec<TransportStep>,
}

fn step(text: &str, file: Option<&str>, code: &str) -> TransportStep {
    TransportStep {
        text: text.into(),
        file: file.map(Into::into),
        code: Some(code.into()),
    }
}

fn read(root: &Path, path: &str) -> Option<String> {
    let file = root.join(path);
    let small = std::fs::metadata(&file).is_ok_and(|m| m.is_file() && m.len() < 1 << 20);
    small.then(|| std::fs::read_to_string(file).ok()).flatten()
}

const ALLOW: &str = "    // Open only with LocDev's local storage. Before you deploy, say who may
    // upload: your own login check goes here, or nobody can.
    allowed: isLocal(),
    // types: [\"image/*\"], maxBytes: 5 * 1024 * 1024,";

/// For apps whose pages LocDev has no helper for.
fn browser_step() -> TransportStep {
    step(
        "In the page, sign the upload, send the file and show it.",
        None,
        r#"// file: from an <input type="file">
const answer = await fetch("/api/uploads", {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({ name: file.name, type: file.type, size: file.size }),
});
const upload = await answer.json();
if (!answer.ok) throw new Error(upload.error);
await fetch(upload.url, { method: upload.method, headers: upload.headers, body: file });
image.src = upload.view; // save upload.key with your data"#,
    )
}

/// The rule a real bucket needs before a browser can send files to it.
fn cors_step() -> TransportStep {
    step(
        "In production, add this CORS rule to the real bucket, with your site's address. LocDev's local storage doesn't need it.",
        None,
        r#"[
  {
    "AllowedOrigins": ["https://your-site.com"],
    "AllowedMethods": ["GET", "PUT"],
    "AllowedHeaders": ["Content-Type"],
    "ExposeHeaders": ["ETag"],
    "MaxAgeSeconds": 3600
  }
]"#,
    )
}

fn usage(from: &str) -> TransportStep {
    step(
        "In the page, send a file and show it. Save the key with your data.",
        None,
        &format!(
            r#"import {{ uploadFile }} from "{from}";

const {{ key, view }} = await uploadFile(input.files[0]);
image.src = view;"#
        ),
    )
}

/// The JavaScript kit with its server half in `server` and browser half in `browser`.
fn js(note: &'static str, docs: &'static str, server: &str, browser: &str) -> Kit {
    Kit {
        note,
        docs,
        registry: Some(Registry::Npm),
        packages: &["@aws-sdk/client-s3", "@aws-sdk/s3-request-presigner"],
        library: vec![
            (format!("{server}.mjs"), SERVER),
            (format!("{server}.d.mts"), SERVER_TYPES),
            (format!("{browser}.mjs"), BROWSER),
            (format!("{browser}.d.mts"), BROWSER_TYPES),
        ],
        route: None,
        steps: Vec::new(),
    }
}

const ADDED: &str = "LocDev adds the upload route, the code that signs the links and a function for the page that sends the file.";
const ALMOST: &str =
    "LocDev adds the code that signs the links; the route is a few lines in your own server.";

fn javascript(root: &Path, package: &serde_json::Value) -> Option<Kit> {
    let has = |name: &str| {
        ["dependencies", "devDependencies"]
            .iter()
            .any(|k| package[k].get(name).is_some())
    };
    let ext = if root.join("tsconfig.json").exists() {
        "ts"
    } else {
        "js"
    };
    if has("next") {
        let src = root.join("src/app").is_dir() || root.join("src/pages").is_dir();
        let app = root.join("app").is_dir() || root.join("src/app").is_dir();
        let base = if src { "src/" } else { "" };
        let mut kit = js(
            ADDED,
            "https://nextjs.org/docs/app/api-reference/file-conventions/route",
            &format!("{base}storage/storage"),
            &format!("{base}storage/browser"),
        );
        if app {
            let typed = if ext == "ts" { ": Request" } else { "" };
            kit.route = Some((
                format!("{base}app/api/uploads/route.{ext}"),
                format!(
                    "// Signs one upload at a time; the file goes from the browser to the storage.
import {{ handleUpload, isLocal }} from \"../../../storage/storage.mjs\";

export function POST(request{typed}) {{
  return handleUpload(request, {{
{ALLOW}
  }});
}}
"
                ),
            ));
            kit.steps.push(usage("../storage/browser.mjs"));
        } else {
            kit.steps.push(step(
                "Create the route in the Pages Router.",
                Some(&format!("{base}pages/api/uploads.{ext}")),
                "import { answerUpload, isLocal } from \"../../storage/storage.mjs\";

export default async function handler(req, res) {
  if (req.method !== \"POST\") return res.status(405).end();
  // Before you deploy, put your own login check in `allowed`.
  const { status, body } = await answerUpload(req.body, { allowed: isLocal() });
  res.status(status).json(body);
}",
            ));
            kit.steps.push(usage("../storage/browser.mjs"));
        }
        return Some(kit);
    }
    if has("nuxt") {
        let mut kit = js(
            ADDED,
            "https://nuxt.com/docs/guide/directory-structure/server",
            "storage/storage",
            "storage/browser",
        );
        kit.route = Some((
            format!("server/api/uploads.post.{ext}"),
            format!(
                "// Signs one upload at a time; the file goes from the browser to the storage.
import {{ handleUpload, isLocal }} from \"~~/storage/storage.mjs\";

export default defineEventHandler((event) =>
  handleUpload(toWebRequest(event), {{
{ALLOW}
  }}),
);
"
            ),
        ));
        kit.steps.push(usage("~~/storage/browser.mjs"));
        return Some(kit);
    }
    if has("@sveltejs/kit") {
        // `lib/server` can't be imported by a page: the keys stay out of it.
        let mut kit = js(
            ADDED,
            "https://svelte.dev/docs/kit/routing#server",
            "src/lib/server/storage",
            "src/lib/upload",
        );
        kit.route = Some((
            format!("src/routes/api/uploads/+server.{ext}"),
            format!(
                "// Signs one upload at a time; the file goes from the browser to the storage.
import {{ handleUpload, isLocal }} from \"../../../lib/server/storage.mjs\";

export const POST = ({{ request{} }}) =>
  handleUpload(request, {{
{ALLOW}
  }});
",
                if ext == "ts" {
                    " }: { request: Request"
                } else {
                    ""
                }
            ),
        ));
        kit.steps.push(usage("../lib/upload.mjs"));
        return Some(kit);
    }
    if has("astro") {
        let mut kit = js(
            ADDED,
            "https://docs.astro.build/en/guides/endpoints/",
            "src/storage/storage",
            "src/storage/browser",
        );
        kit.route = Some((
            format!("src/pages/api/uploads.{ext}"),
            format!(
                "// Signs one upload at a time; the file goes from the browser to the storage.
import {{ handleUpload, isLocal }} from \"../../storage/storage.mjs\";

// Runs per request: in production the site needs an adapter (Node.js, Vercel…).
export const prerender = false;

export const POST = ({{ request{} }}) =>
  handleUpload(request, {{
{ALLOW}
  }});
",
                if ext == "ts" {
                    " }: { request: Request"
                } else {
                    ""
                }
            ),
        ));
        kit.steps.push(usage("../storage/browser.mjs"));
        return Some(kit);
    }
    let import = "import { answerUpload, isLocal } from \"./storage/storage.mjs\";\n\n";
    let rule = "  // Before you deploy, put your own login check in `allowed`.\n";
    let route = if has("fastify") || has("@nestjs/platform-fastify") {
        format!(
            "{import}app.post(\"/api/uploads\", async (request, reply) => {{
{rule}  const {{ status, body }} = await answerUpload(request.body, {{ allowed: isLocal() }});
  return reply.code(status).send(body);
}});"
        )
    } else if has("hono") {
        "import { handleUpload, isLocal } from \"./storage/storage.mjs\";

// Before you deploy, put your own login check in `allowed`.
app.post(\"/api/uploads\", (c) => handleUpload(c.req.raw, { allowed: isLocal() }));"
            .into()
    } else if has("@nestjs/core") {
        "import { Body, Controller, HttpException, Post } from \"@nestjs/common\";

@Controller(\"api/uploads\")
export class UploadsController {
  @Post()
  async sign(@Body() file: unknown) {
    // Imported here because Nest compiles to CommonJS by default.
    const { answerUpload, isLocal } = await import(\"../storage/storage.mjs\");
    // Before you deploy, put your own guard on this route and allowed: true.
    const { status, body } = await answerUpload(file, { allowed: isLocal() });
    if (status !== 200) throw new HttpException(body, status);
    return body;
  }
}"
        .into()
    } else if has("express") {
        format!(
            "{import}app.post(\"/api/uploads\", express.json(), async (req, res) => {{
{rule}  const {{ status, body }} = await answerUpload(req.body, {{ allowed: isLocal() }});
  res.status(status).json(body);
}});"
        )
    } else if has("koa") {
        format!(
            "{import}// ctx.request.body comes from your body parser (@koa/bodyparser).
app.use(async (ctx, next) => {{
  if (ctx.method !== \"POST\" || ctx.path !== \"/api/uploads\") return next();
{rule}  Object.assign(ctx, await answerUpload(ctx.request.body, {{ allowed: isLocal() }}));
}});"
        )
    } else if has("elysia") {
        format!(
            "{import}app.post(\"/api/uploads\", async ({{ body: file, set }}) => {{
{rule}  const {{ status, body }} = await answerUpload(file, {{ allowed: isLocal() }});
  set.status = status;
  return body;
}});"
        )
    } else if [
        "vite",
        "react-scripts",
        "@angular/core",
        "react",
        "vue",
        "svelte",
    ]
    .iter()
    .any(|name| has(name))
    {
        return None;
    } else {
        format!(
            "{import}// In your http.createServer((req, res) => …) handler, made async:
if (req.method === \"POST\" && req.url === \"/api/uploads\") {{
  let text = \"\";
  for await (const chunk of req) text += chunk;
{rule}  const {{ status, body }} = await answerUpload(JSON.parse(text), {{ allowed: isLocal() }});
  res.writeHead(status, {{ \"Content-Type\": \"application/json\" }});
  return res.end(JSON.stringify(body));
}}"
        )
    };
    let mut kit = js(ALMOST, AWS_JS, "storage/storage", "storage/browser");
    let how = match package["type"] == "module" {
        true => "Add the route to your server.",
        false => {
            "Add the route to your server. A CommonJS file reads the module with require, from Node.js 22.12 on."
        }
    };
    kit.steps.push(step(how, None, &route));
    kit.steps.push(usage("./storage/browser.mjs"));
    Some(kit)
}

fn python(root: &Path) -> Kit {
    let files = ["requirements.txt", "pyproject.toml", "Pipfile"];
    let text: String = files.iter().filter_map(|f| read(root, f)).collect();
    let text = text.to_lowercase();
    let route = if root.join("manage.py").exists() {
        step(
            "Add the view and its address. Django checks the CSRF token: send it in the page's request as X-CSRFToken.",
            Some("urls.py"),
            r#"import json

from django.http import JsonResponse
from django.urls import path
from django.views.decorators.http import require_POST

from object_storage import answer_upload, is_local


@require_POST
def uploads(request):
    # Before you deploy: allowed=request.user.is_authenticated
    status, body = answer_upload(json.loads(request.body), allowed=is_local())
    return JsonResponse(body, status=status)


urlpatterns += [path("api/uploads", uploads)]"#,
        )
    } else if text.contains("fastapi") {
        step(
            "Add the route to the app.",
            None,
            r#"from fastapi import Request
from fastapi.responses import JSONResponse

from object_storage import answer_upload, is_local


@app.post("/api/uploads")
async def uploads(request: Request):
    # Before you deploy, put your own login check in `allowed`.
    status, body = answer_upload(await request.json(), allowed=is_local())
    return JSONResponse(body, status)"#,
        )
    } else {
        step(
            "Add the route to the app.",
            None,
            r#"from flask import request

from object_storage import answer_upload, is_local


@app.post("/api/uploads")
def uploads():
    # Before you deploy, put your own login check in `allowed`.
    status, body = answer_upload(request.get_json(silent=True), allowed=is_local())
    return body, status"#,
        )
    };
    Kit {
        note: ALMOST,
        docs: "https://docs.aws.amazon.com/boto3/latest/guide/s3-presigned-urls.html",
        registry: Some(Registry::Pypi),
        packages: &["boto3"],
        library: vec![("object_storage.py".into(), PYTHON)],
        route: None,
        steps: vec![route, browser_step()],
    }
}

fn laravel() -> Kit {
    Kit {
        note: "Laravel signs links by itself. LocDev sets its S3 disk through the environment and installs the official driver.",
        docs: "https://laravel.com/docs/filesystem#temporary-upload-urls",
        registry: Some(Registry::Packagist),
        packages: &["league/flysystem-aws-s3-v3"],
        library: Vec::new(),
        route: None,
        steps: vec![
            step(
                "Add the route. Laravel checks the CSRF token: send it in the page's request as X-CSRF-TOKEN.",
                Some("routes/web.php"),
                r#"use Illuminate\Http\Request;
use Illuminate\Support\Facades\Route;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Str;

Route::post('/api/uploads', function (Request $request) {
    // Before you deploy, use your own rule: ->middleware('auth') and no abort.
    abort_unless(app()->isLocal(), 403);

    $file = $request->validate([
        'name' => ['required', 'string'],
        'type' => ['required', 'string', 'regex:#^(image/.+|application/pdf)$#'],
        'size' => ['required', 'integer', 'between:1,10485760'],
    ]);
    $key = 'uploads/'.Str::uuid().'-'.preg_replace('/[^A-Za-z0-9_.-]+/', '-', $file['name']);

    // The link works for five minutes. It doesn't fix the type or the size:
    // when the form brings the key back, check mimeType($key) and size($key).
    ['url' => $url] = Storage::disk('s3')->temporaryUploadUrl($key, now()->addMinutes(5));

    return [
        'key' => $key,
        'url' => $url,
        'method' => 'PUT',
        'headers' => ['Content-Type' => $file['type']],
        'view' => Storage::disk('s3')->temporaryUrl($key, now()->addHour()),
    ];
});"#,
            ),
            browser_step(),
        ],
    }
}

fn php() -> Kit {
    Kit {
        note: ALMOST,
        docs: "https://docs.aws.amazon.com/sdk-for-php/v3/developer-guide/s3-presigned-url.html",
        registry: Some(Registry::Packagist),
        packages: &["aws/aws-sdk-php"],
        library: vec![("object_storage.php".into(), PHP)],
        route: None,
        steps: vec![
            step(
                "Answer the upload route where the site handles requests.",
                None,
                r#"require __DIR__ . '/vendor/autoload.php';
require __DIR__ . '/object_storage.php';

use function LocDev\Storage\{answerUpload, isLocal};

// POST /api/uploads
$file = json_decode(file_get_contents('php://input'), true);
// Before you deploy, put your own login check in place of isLocal().
// When a form brings the key back, call checkUpload($key) before saving it.
[$status, $body] = answerUpload($file, isLocal());
http_response_code($status);
header('Content-Type: application/json');
echo json_encode($body);"#,
            ),
            browser_step(),
        ],
    }
}

fn rails() -> Kit {
    Kit {
        note: "Active Storage signs links by itself. LocDev sets the account through the environment; the service is a few lines of configuration.",
        docs: "https://guides.rubyonrails.org/active_storage_overview.html",
        registry: Some(Registry::Rubygems),
        packages: &["aws-sdk-s3"],
        library: Vec::new(),
        route: None,
        steps: vec![
            step(
                "Add the service. The SDK reads the keys, the region and the endpoint from the environment.",
                Some("config/storage.yml"),
                r#"amazon:
  service: S3
  bucket: <%= ENV["AWS_BUCKET"] %>
  force_path_style: <%= ENV["AWS_USE_PATH_STYLE_ENDPOINT"] == "true" %>"#,
            ),
            step(
                "Use it, here and in production.rb.",
                Some("config/environments/development.rb"),
                "config.active_storage.service = :amazon",
            ),
            step(
                "In the form, send the file straight to the storage.",
                None,
                "<%= form.file_field :photo, direct_upload: true %>",
            ),
        ],
    }
}

fn go(root: &Path) -> Kit {
    let module = read(root, "go.mod")
        .and_then(|t| {
            let line = t.lines().find(|l| l.starts_with("module "))?.to_string();
            Some(line["module ".len()..].trim().to_string())
        })
        .unwrap_or_else(|| "your-module".into());
    Kit {
        note: ALMOST,
        docs: "https://docs.aws.amazon.com/sdk-for-go/v2/developer-guide/sdk-utilities-s3.html",
        registry: Some(Registry::Go),
        packages: &[
            "github.com/aws/aws-sdk-go-v2/config",
            "github.com/aws/aws-sdk-go-v2/service/s3",
        ],
        library: vec![("storage/storage.go".into(), GO)],
        route: None,
        steps: vec![
            step(
                "Add the route where the server starts.",
                None,
                &format!(
                    r#"import "{module}/storage"

files, err := storage.New(context.Background())
if err != nil {{
	log.Fatal(err)
}}
// Before you deploy, put your own login check in place of IsLocal.
// When a form brings the key back, call files.CheckUpload before saving it.
mux.Handle("POST /api/uploads", files.Handler(func(r *http.Request) bool {{
	return storage.IsLocal()
}}))"#
                ),
            ),
            browser_step(),
        ],
    }
}

/// Only the environment: LocDev has no code of its own to offer.
fn bare(note: &'static str, registry: Option<Registry>, packages: &'static [&'static str]) -> Kit {
    Kit {
        note,
        docs: "https://docs.aws.amazon.com/AmazonS3/latest/userguide/using-presigned-url.html",
        registry,
        packages,
        library: Vec::new(),
        route: None,
        steps: Vec::new(),
    }
}

fn kit(root: &Path, stack: &Stack) -> Kit {
    if stack.kind == ProjectKind::Laravel {
        return laravel();
    }
    if stack.kind == ProjectKind::Wordpress {
        return bare(
            "WordPress keeps its uploads in its own folder; sending them to a bucket is a plugin's job. The site gets the variables.",
            None,
            &[],
        );
    }
    let has = |file: &str| root.join(file).is_file();
    if has("Gemfile") && has("config/application.rb") {
        return rails();
    }
    if ["manage.py", "requirements.txt", "pyproject.toml", "Pipfile"]
        .iter()
        .any(|f| has(f))
    {
        return python(root);
    }
    if has("go.mod") {
        return go(root);
    }
    let package = read(root, "package.json").and_then(|t| serde_json::from_str(&t).ok());
    if let Some(kit) = package.as_ref().and_then(|p| javascript(root, p)) {
        return kit;
    }
    if has("composer.json") {
        return php();
    }
    if locdev_dotnet(root) {
        return bare(
            "The site gets the variables, which the AWS SDK for .NET reads by itself. LocDev has no code of its own for .NET yet.",
            Some(Registry::Nuget),
            &["AWSSDK.S3"],
        );
    }
    if package.is_some() || stack.kind == ProjectKind::Static {
        return bare(
            "This project runs only in the browser, and links are signed on a server: keys in a page are public. Add the route to the server the app talks to.",
            None,
            &[],
        );
    }
    bare(
        "The site gets the variables, which the official AWS SDKs read by themselves. LocDev has no code of its own for this framework yet.",
        None,
        &[],
    )
}

fn locdev_dotnet(root: &Path) -> bool {
    std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| e.path().extension().is_some_and(|x| x == "csproj"))
}

/// What the project would get. `declared` are the packages it already has.
pub fn plan(
    root: &Path,
    stack: &Stack,
    declared: impl Fn(Registry) -> Vec<String>,
) -> Result<StoragePlan, String> {
    let mut kit = kit(root, stack);
    let typescript = root.join("tsconfig.json").exists();
    let mut files: Vec<TransportFile> = Vec::new();
    for (path, text) in &kit.library {
        if path.ends_with(".d.mts") && !typescript {
            continue;
        }
        let before = read(root, path);
        if let Some(before) = &before {
            if same(before, text) {
                continue;
            }
            if !before.contains(MARKER) {
                return Err(format!(
                    "the project already has a {path} that isn't LocDev's; LocDev doesn't overwrite it"
                ));
            }
        }
        files.push(file(
            path.clone(),
            before.as_deref(),
            text.to_string(),
            true,
        ));
    }
    if let Some((path, text)) = kit.route.take() {
        // The same route in the other language is the project's too.
        let stem = path.rsplit_once('.').map_or(path.as_str(), |(s, _)| s);
        let there = ["ts", "js", "mjs", "mts"]
            .iter()
            .map(|ext| format!("{stem}.{ext}"))
            .find_map(|p| read(root, &p).map(|text| (p, text)));
        match there {
            None => files.push(file(path, None, text, false)),
            // Edited or not, it is the user's from the first time on.
            Some((_, current)) if current.contains("handleUpload") => {}
            Some((path, _)) => kit.steps.insert(
                0,
                step(
                    "The project already has this route. LocDev's would be:",
                    Some(&path),
                    &text,
                ),
            ),
        }
    }
    let packages = match kit.registry {
        Some(registry) => {
            let have = declared(registry);
            kit.packages
                .iter()
                .filter(|p| !have.iter().any(|h| h == *p))
                .map(|p| p.to_string())
                .collect()
        }
        None => Vec::new(),
    };
    if !kit.steps.is_empty() {
        kit.steps.push(cors_step());
    }
    Ok(StoragePlan {
        framework: stack.framework.clone(),
        note: kit.note.into(),
        docs: kit.docs.into(),
        hash: hash(&files),
        files,
        steps: kit.steps,
        packages,
        registry: kit.registry,
    })
}

/// Writes the plan the user reviewed; `expected` is its hash.
pub fn apply(
    root: &Path,
    stack: &Stack,
    declared: impl Fn(Registry) -> Vec<String>,
    expected: &str,
) -> Result<StoragePlan, String> {
    let reviewed = plan(root, stack, &declared)?;
    if reviewed.hash != expected {
        return Err("the project changed since you reviewed the files; review it again".into());
    }
    write(root, &reviewed.files)?;
    plan(root, stack, declared)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (path, text) in files {
            let path = dir.path().join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        dir
    }

    fn none(_: Registry) -> Vec<String> {
        Vec::new()
    }

    #[test]
    fn the_route_is_written_once_and_then_it_is_the_users() {
        let dir = project(&[
            ("package.json", r#"{"dependencies":{"next":"16"}}"#),
            ("tsconfig.json", "{}"),
            ("app/page.tsx", ""),
        ]);
        let stack = Stack::default();
        let first = plan(dir.path(), &stack, none).unwrap();
        let paths: Vec<&str> = first.files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                "storage/storage.mjs",
                "storage/storage.d.mts",
                "storage/browser.mjs",
                "storage/browser.d.mts",
                "app/api/uploads/route.ts"
            ]
        );
        assert_eq!(first.packages.len(), 2);
        assert!(apply(dir.path(), &stack, none, "other").is_err());
        let done = apply(dir.path(), &stack, none, &first.hash).unwrap();
        assert!(done.files.is_empty());

        let route = dir.path().join("app/api/uploads/route.ts");
        let mine = std::fs::read_to_string(&route).unwrap() + "// mine\n";
        std::fs::write(&route, &mine).unwrap();
        assert!(plan(dir.path(), &stack, none).unwrap().files.is_empty());
    }

    #[test]
    fn a_file_of_the_project_is_never_replaced() {
        let dir = project(&[
            ("package.json", r#"{"dependencies":{"express":"5"}}"#),
            ("storage/storage.mjs", "export const mine = 1;"),
        ]);
        let error = plan(dir.path(), &Stack::default(), none).unwrap_err();
        assert!(error.contains("isn't LocDev's"), "{error}");
        let dir = project(&[
            ("package.json", r#"{"dependencies":{"next":"16"}}"#),
            ("app/api/uploads/route.js", "export const POST = mine;"),
        ]);
        let plan = plan(dir.path(), &Stack::default(), none).unwrap();
        assert!(!plan.files.iter().any(|f| f.path.starts_with("app/")));
        assert!(plan.steps[0].text.contains("already has this route"));
    }

    #[test]
    fn each_language_gets_its_official_sdk() {
        for (files, registry, package) in [
            (vec![("manage.py", "")], Registry::Pypi, "boto3"),
            (
                vec![("composer.json", "{}")],
                Registry::Packagist,
                "aws/aws-sdk-php",
            ),
            (
                vec![("Gemfile", ""), ("config/application.rb", "")],
                Registry::Rubygems,
                "aws-sdk-s3",
            ),
            (
                vec![("go.mod", "module shop\n")],
                Registry::Go,
                "github.com/aws/aws-sdk-go-v2/config",
            ),
        ] {
            let dir = project(&files);
            let plan = plan(dir.path(), &Stack::default(), none).unwrap();
            assert_eq!(plan.registry, Some(registry));
            assert_eq!(plan.packages[0], package);
            assert!(!plan.steps.is_empty());
        }
        let spa = project(&[("package.json", r#"{"dependencies":{"react":"19"}}"#)]);
        let plan = plan(spa.path(), &Stack::default(), none).unwrap();
        assert!(plan.packages.is_empty() && plan.files.is_empty());
        assert!(plan.note.contains("only in the browser"));
    }
}
