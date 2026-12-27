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
