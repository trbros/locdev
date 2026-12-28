import { t } from "@/lib/i18n";

/**
 * Fixed texts the daemon sends that the app shows through t(): the steps of a
 * new project's plan (crates/locdev-scaffold/src/plan.rs). Never called; the
 * literal t() calls make the i18n check require their translations. The
 * frameworks' and tools' texts come from src/generated/ (see i18n-check.mjs).
 */
export function planStepLabels(): string[] {
  return [
    t("Add Actix Web"),
    t("Add Axum"),
    t("Add Tokio"),
    t("Add the chosen packages"),
    t("Add the web app pack"),
    t("Build the front-end"),
    t("Create the Cargo package"),
    t("Create the Django project"),
    t("Create the project"),
    t("Create the virtual environment"),
    t("Create the workspace"),
    t("Download WordPress"),
    t("Initialize a Git repository"),
    t("Install Django"),
    t("Install the front-end dependencies"),
    t("Run the migrations"),
  ];
}

/** What `locdev-subdomains` says about a framework, in the app's language. */
export const transportText = (text: string) => t(text);

/** Never called, like planStepLabels: crates/locdev-subdomains/src/frameworks.rs. */
export function transportTexts(): string[] {
  return [
    t(
      "The site is made of ready files: nothing in it runs per request. In production, point each subdomain at its folder in the host's own settings (rewrites by host).",
    ),
    t(
      "The pages are chosen in the browser: LocDev adds the rules and a function that says which subdomain it is, and the app picks its routes with it.",
    ),
    t(
      "Return the transport's response where the file lets the request through (`NextResponse.next()`). The matcher has to cover the subdomains' pages.",
    ),
    t(
      '`output: "export"` makes a static site, and Next.js runs no proxy in it: in production the subdomains need rewrites in the host\'s settings.',
    ),
    t(
      "In production, let SvelteKit see the real host: with adapter-node, leave ORIGIN unset and use PROTOCOL_HEADER and HOST_HEADER.",
    ),
    t("Export the transport's `reroute`. If the file already has one, call it with the path the transport returns."),
    t("Put the transport first with Astro's `sequence`."),
    t(
      'Astro builds static pages here, and those have no request to read. Add an adapter and `output: "server"` (or `export const prerender = false` on the subdomains\' pages).',
    ),
    t("LocDev's transport was made for Nuxt 3 and 4 and wasn't tested with this version."),
    t("Add the transport's `history` to the router options."),
    t("In production the host has to answer every subdomain with the same index.html."),
    t("Wrap the router's history with the transport."),
    t("Deploy the `subdomains` folder with the server: it is read when the server starts."),
    t("Import the transport in the file that starts the server."),
    t("Wrap the `fetch` handler the server gets."),
    t("Choose the routes by subdomain."),
    t("The project already has a package that routes by host."),
    t("Production needs the subdomains in ALLOWED_HOSTS: a leading dot (`.shop.com`) covers them all."),
    t("Wrap `application` at the end of the file."),
    t("Wrap `application` in the project's wsgi.py (and asgi.py)."),
    t("Add the middleware right after the app is created."),
    t(
      "The front controller gets the new address in `$_SERVER['REQUEST_URI']`. Pages that are files of their own (`users.php`) aren't routed by it.",
    ),
    t("Add this as the front controller's first line."),
    t(
      "Laravel routes by host: `Route::domain('admin.'.config('app.domain'))->group(…)`, which also takes a variable subdomain.",
    ),
    t('Rails routes by host: `constraints subdomain: "admin" do … end`.'),
    t("WordPress does it with a multisite network in subdomain mode."),
    t('ASP.NET Core routes by host: `RequireHost("admin.shop.com")` or `[Host]`.'),
    t('Go\'s `http.ServeMux` takes a host in the pattern: `mux.Handle("admin.shop.com/", admin)`.'),
    t("Symfony routes by host: `#[Route('/', host: 'admin.shop.com')]`, which also takes a variable subdomain."),
    t(
      "The browser half of this framework routes by the address it sees, so a rewrite on the server would make the two disagree. Read the `Host` header in the root loader and choose what to show there.",
    ),
    t(
      "LocDev has no transport for this stack. The app gets the subdomain in the `Host` header, here and in production: route by it.",
    ),
    t("No production domain yet: the subdomains work on this computer, and once deployed only the main site answers."),
  ];
}

/** Patterns of `locdev-deps` (search.rs) with something of the package in them. */
const PACKAGE_PATTERNS: [RegExp, (value: string) => string][] = [
  [
    /^The package is (\d+) days old\./,
    (n) => t("The package is {n} days old. Check that the name is the one you want.", { n }),
  ],
  [/^Few people use it: (\d+) downloads last week\.$/, (n) => t("Few people use it: {n} downloads last week.", { n })],
  [/^Few people use it: (\d+) installs last month\.$/, (n) => t("Few people use it: {n} installs last month.", { n })],
  [
    /^Few people use it: (\d+) downloads in 90 days\.$/,
    (n) => t("Few people use it: {n} downloads in 90 days.", { n }),
  ],
  [/^Few people use it: (\d+) downloads in total\.$/, (n) => t("Few people use it: {n} downloads in total.", { n })],
  [/^Deprecated: (.*)$/s, (deprecated) => t("Deprecated: {deprecated}", { deprecated })],
  [
    /^Abandoned by its author, who suggests (.*)\.$/,
    (other) => t("Abandoned by its author, who suggests {other}.", { other }),
  ],
  [
    /^(\S+) names another source, so/,
    (file) => t("{file} names another source, so the package may not come from the registry checked here.", { file }),
  ],
  [
    /^NuGet reserved this name for its owner \((.*)\)\.$/,
    (owner) => t("NuGet reserved this name for its owner ({owner}).", { owner }),
  ],
];

/** What `locdev-deps` says about a new package, in the app's language. */
export function packageText(text: string): string {
  for (const [pattern, translated] of PACKAGE_PATTERNS) {
    const found = text.match(pattern);
    if (found) return translated(found[1]);
  }
  return t(text);
}

/** What `locdev-storage` says about a provider or a framework. */
export const storageText = (text: string) => t(text);

/** Why a webhook wasn't delivered: crates/locdev-proxy/src/hooks.rs. */
export function webhookError(text: string) {
  if (text === "the site isn't running") return t("the site isn't running");
  if (text === "the site didn't answer in 30 seconds") return t("the site didn't answer in 30 seconds");
  return text.replace("the site closed the connection", t("the site closed the connection"));
}

/** Never called, like planStepLabels: crates/locdev-deps/src/{search,add}.rs and crates/locdev-storage/src/{provider,kit}.rs. */
export function packageAndStorageTexts(): string[] {
  return [
    t("It doesn't say where its source code is."),
    t("Reported as malware. LocDev doesn't install it."),
    t("Built and published by its public CI, with a signed record (provenance) in the registry."),
    t("It has an install script, which only runs if you allow it."),
    t("Packagist installs from the repository above; it doesn't verify who publishes."),
    t("Abandoned by its author."),
    t("Its author withdrew this version."),
    t("It has no wheel: installing runs its build code, which only happens if you allow it."),
    t("Its authors need two-factor sign-in to publish."),
    t("Published straight from its repository's CI (trusted publishing)."),
    t("The name is the address of its source, and Go checks the download against a public log (sum.golang.org)."),
    t(
      "In IAM, create a user with an access key and a policy for this bucket only: s3:ListBucket, s3:GetObject, s3:PutObject and s3:DeleteObject.",
    ),
    t(
      "In R2 → Manage API tokens, create a token with Object Read & Write for this bucket. The account ID is on the same page.",
    ),
    t(
      "In Spaces Object Storage → Access Keys, create a key with Read/Write/Delete for this bucket. The region is the bucket's, like nyc3.",
    ),
    t(
      "In Application Keys, create a key for this bucket with read and write. The region is in the bucket's endpoint, like us-west-004.",
    ),
    t("In Access Keys, create a key for a sub-user whose policy covers this bucket. The region is the bucket's."),
    t(
      "In Storage → Settings, turn on the S3 connection and create an access key. These keys skip Row Level Security: keep them on the server.",
    ),
    t("Any service with the S3 API: its address, a region (us-east-1 when it has none) and an access key."),
    t("In the page, sign the upload, send the file and show it."),
    t(
      "In production, add this CORS rule to the real bucket, with your site's address. LocDev's local storage doesn't need it.",
    ),
    t("In the page, send a file and show it. Save the key with your data."),
    t("LocDev adds the upload route, the code that signs the links and a function for the page that sends the file."),
    t("LocDev adds the code that signs the links; the route is a few lines in your own server."),
    t("Create the route in the Pages Router."),
    t("Add the route to your server."),
    t("Add the route to your server. A CommonJS file reads the module with require, from Node.js 22.12 on."),
    t("Add the view and its address. Django checks the CSRF token: send it in the page's request as X-CSRFToken."),
    t("Add the route to the app."),
    t(
      "Laravel signs links by itself. LocDev sets its S3 disk through the environment and installs the official driver.",
    ),
    t("Add the route. Laravel checks the CSRF token: send it in the page's request as X-CSRF-TOKEN."),
    t("Answer the upload route where the site handles requests."),
    t(
      "Active Storage signs links by itself. LocDev sets the account through the environment; the service is a few lines of configuration.",
    ),
    t("Add the service. The SDK reads the keys, the region and the endpoint from the environment."),
    t("Use it, here and in production.rb."),
    t("In the form, send the file straight to the storage."),
    t("Add the route where the server starts."),
    t("The project already has this route. LocDev's would be:"),
    t("Bundler always compiles a gem's native code; it can't be turned off."),
    t(
      "WordPress keeps its uploads in its own folder; sending them to a bucket is a plugin's job. The site gets the variables.",
    ),
    t(
      "The site gets the variables, which the AWS SDK for .NET reads by itself. LocDev has no code of its own for .NET yet.",
    ),
    t(
      "This project runs only in the browser, and links are signed on a server: keys in a page are public. Add the route to the server the app talks to.",
    ),
    t(
      "The site gets the variables, which the official AWS SDKs read by themselves. LocDev has no code of its own for this framework yet.",
    ),
  ];
}
