# Changelog

[English](CHANGELOG.md) · [Português (Brasil)](CHANGELOG.pt-BR.md) · [Español](CHANGELOG.es.md) · [日本語](CHANGELOG.ja.md)

LocDev's first public version is its initial release, 0.19.0: the desktop
app 0.19.0 with the daemon and CLI 0.18.0. Everything from 0.1.0 up to it
went through internal testing and testing with selected users, so it is all
listed here as part of the initial release. From now on, each release gets
its own entry.

The daemon/CLI and the desktop app have separate version numbers: a change
only in the UI or the app shell moves the app's, a change in the daemon or
the CLI moves theirs. A heading names both when they differ.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Sections: Added, Changed, Fixed, Security, Breaking.

Installer availability depends on [published releases](https://github.com/trbros/locdev/releases). [Full documentation](https://locdev.app/en/docs).

## [0.24.2] - 2027-01-02

App 0.24.2 with daemon and CLI 0.23.0.

### Security

- Updated both versions of `zbus` in the Rust dependency tree to **5.19.3** and
  **6.12.0** to address advisory `RUSTSEC-2026-0752`.
- Updated `js-yaml` from 4.3.2 to **4.3.3** in the desktop app's lockfile.
- In the JavaScript source for `@locdev/subdomains`, trimming trailing slashes
  now takes linear time, even for paths with long runs of slashes.

### Changed

- The desktop and documentation site now run their dependency audits in a
  separate CI job. Both audits can run even if the Rust check fails.
- Added contribution guidelines, a code of conduct, contributor credits,
  issue forms and a pull request checklist.

### Fixed

- The desktop translation checker now uses JSON serialization to handle
  single-quoted strings. The documentation tests now verify that README links
  point to the correct HTTPS domain and documentation path.

## [0.24.1] - 2026-12-30

App 0.24.1 with daemon and CLI 0.23.0.

### Fixed

- **Updating the standalone CLI on Windows** no longer fails halfway when the
  daemon takes a moment to end: the install script waits for it.

## [0.24.0] - 2026-12-30

App 0.24.0 with daemon and CLI 0.23.0.

### Added

- **A system notification when a new version is out**, even with the app
  closed, and also for releases that only change the app.
- **Update now**: the notice shown when LocDev opens updates in one click. It
  downloads the new version with your sites up, stops the sites and the
  daemon, installs, opens LocDev again and starts exactly what was running.
  If the installation fails, everything comes back on the version you had.

### Changed

- LocDev looks for new versions every time it opens and every 6 hours,
  instead of once a day.

### Fixed

- Windows: databases and other services whose program or folder is written
  between quotes (`C:\Program Files\…`) now start instead of failing at once.
- MySQL: the address LocDev shows (`root` at `127.0.0.1`) connects. The server
  used to refuse it.

### Security

- The D-Bus library LocDev uses on Linux no longer fails or uses up memory when
  another program sends it a crafted message (RUSTSEC-2026-0740 and
  RUSTSEC-2026-0741).

## [0.23.0] - 2026-12-29

App 0.23.0 with daemon and CLI 0.22.0.

### Added

- **Subdomains for frameworks that don't have them**: Next.js, Nuxt, SvelteKit,
  Astro, Express, Fastify, NestJS, Django, Flask, FastAPI, PHP and others can
  answer `admin.shop.test/users` with their own `/admin/users`, and
  `acme.shop.test` with `/tenants/acme`. LocDev adds a small piece of code to
  the project, after showing it, and it works the same in production, without
  LocDev or any dependency. In Site → Settings → subdomains, or
  `locdev subdomain setup`.
- **Subdomains in the deploy checks**: the Deploy tab says when they aren't
  connected to the app or have no production domain.
- **File storage on your computer**: Tools → Storage or `locdev storage` turn on
  an S3-compatible server that checks signatures for real, so uploads and
  signed links work without an account. The page shows each site's files, with
  previews, signed links and why a request was refused.
- **Upload code for your framework**: LocDev shows and then adds the code that
  signs uploads, with the official SDK, for Next.js, Nuxt, SvelteKit, Astro,
  Node.js servers, Django, Flask, FastAPI, Laravel, PHP, Rails and Go. It works
  the same in production, without LocDev.
- **Amazon S3, Cloudflare R2, DigitalOcean Spaces, Backblaze B2, Wasabi,
  Supabase and other S3-compatible services**: save an account and use it in a
  site. The secret key is encrypted in the vault, and the site gets it by the
  environment.
- **Search and install packages**: the Dependencies tab and `locdev deps add`
  search the official registries (npm, Packagist, PyPI, RubyGems, crates.io,
  NuGet, Go) and show what each one can verify, known vulnerabilities and the
  exact command before installing. Packages reported as malware are refused.
- **Webhooks**: Tools → Webhooks and `locdev webhook` show what each site
  received from Stripe, GitHub, Mercado Pago, Shopify, Paddle, Slack and
  Standard Webhooks (Svix, Clerk, Resend), check the signature and send it
  again, edited or not, with a new valid one. Samples need no account.
- **LocDev on your phone**: LocDev Mobile, the Android app coming soon to
  Google Play, pairs by QR code over the local network, encrypted, and shows,
  starts and stops projects. It keeps several computers and reconnects by
  itself when LocDev starts. With full access it also has a terminal with the
  computer's shells, a code editor, previews of images and Markdown, databases,
  processes, package updates, Git, GitHub, the Debug Center's errors, service
  backups, the doctor, public links and webhooks. Off until you turn it on, in
  Settings → Phone or `locdev mobile`.
- **`locdev mcp`**: Claude Code, Cursor, Codex, VS Code and other agents see
  your sites, errors, emails, webhooks and database rows, without secrets or
  writes to databases.
- **A database for each branch**: a new worktree can get its own copy of the
  local PostgreSQL, MySQL, MariaDB or SQLite database, removed with it
  (`locdev git worktree add --copy-db`).
- **`locdev.toml` and `locdev setup`**: commit how the project runs, and a clone
  becomes a running site with one command, shown before it runs.
- **Social login on `.test`**: a return address on `localhost` that Google and
  others accept, sent on to the site, and a test sign-in provider that needs
  no account (`locdev oauth`).

### Fixed

- **A site's Environment tab** no longer fails with "undefined is not an
  object" when the site has shared variables and none of them is turned off.
  The site's settings no longer fail either with the subdomains off and no
  rules.
- **Building from source**: `pnpm tauri dev` no longer gives up while the daemon
  compiles for the first time, opens its own window with the installed LocDev
  running, and works in the terminal of a VS Code from snap. `pnpm tauri build`
  makes the installers without the updates key.

## [0.22.0] - 2026-12-27

App 0.22.0 with daemon and CLI 0.21.0.

### Added

- **An address for what already runs on a port**: a Docker container or a
  server started in a terminal opens at a `.test` address with HTTPS, without
  LocDev running it. The number works by itself (`https://8001.test`), and
  Tools → Local ports or `locdev forward 8001 shop` give it a name. The list
  of open ports shows each container's or program's name.
- **LocDev asks when a server appears**: when a container or a server in a
  project folder starts answering, the app opens and offers it an address, once
  per server. Tools → Local ports or `locdev forward ask off` turn it off.
- **Get this computer ready**: the first `locdev start` and the Dashboard show
  what is left to set up (`.test`, HTTPS, ports 80 and 443), and
  `locdev doctor --fix` does it with you, asking before each change.
- **Coming from another tool**: LocDev finds the sites of Laragon, Herd, Valet,
  XAMPP, WampServer and MAMP and serves them where they are, without touching
  the files.

### Changed

- Doctor names the program that holds port 80 or 443, checks all of LocDev's
  folders and whether it may read each project, and in the app has a button
  next to what it can solve.

### Fixed

- After installing a new version over LocDev, the old daemon kept running and new
  features failed with a long "unknown request" message. The app now says so on
  any page, with a button that restarts it.
- Doctor warned about a missing PHP, Composer, Node.js or npm even when LocDev
  had installed it.
- The terminal UI dropped the backslashes of a Windows path in quotes.

## [0.21.0] - 2026-12-25

App 0.21.0 with daemon and CLI 0.20.0.

### Added

- **Open on your phone**: a site gets an address on your local network, with
  its QR code, for the devices on the same Wi-Fi. Vite's assets and hot reload
  work there too, also next to Laravel. In a site's menu, in the address bar,
  in Tools → Tunnels and as `locdev lan start|stop|list`.
- A site's Overview offers to install the versions it asks for and that
  aren't on this computer: Node.js, PHP, npm, pnpm, Yarn, Bun and Composer.
  In the terminal, `locdev runtime install --site <site>`.
- LocDev downloads Bun and npm, any published version, verified like the
  others. Tools → Installers installs Bun the same way.
- A site's Overview shows the project's README.
- `.bun-version` and the lockfiles (`pnpm-lock.yaml`, `yarn.lock`,
  `bun.lock`) say which package manager a site needs.

### Changed

- The splash doesn't hold a fixed time anymore, and its animation no longer
  keeps the processor busy. The daemon searches for the runtimes in parallel
  and remembers the result.
- Notifications are grouped by site and, inside it, by type, with filters and
  actions per site. Long lists load a part at a time, so scrolling doesn't
  stall.
- Dialogs darken the window instead of blurring it, which was slow without a
  good graphics card.

### Fixed

- On Windows, LocDev could stop answering for several seconds, right after it
  started and every two minutes: it held up everything else while it asked
  PowerShell about the `.test` addresses.
- Stopping LocDev with a project creation open in a terminal left the daemon
  and that program running in the background.
- The app stayed on the splash until its 8-second limit on systems that don't
  draw a hidden window: the main window waited for its own first frame.
- Vite and Angular (SSR) refused a site's `.test` address ("Blocked request",
  error 400) unless the project's configuration allowed it.
- Nuxt answered 403 while its first build ran, instead of its loading page.
- New project: Symfony stopped at a question about Docker, and Nuxt with pnpm
  at the approval of build scripts.
- Downloads failed behind an antivirus or a company proxy that inspects
  HTTPS: LocDev now trusts the certificates the system trusts.
- The documentation links of Solid and SolidStart, which Solid 2 moved. New
  Solid 2 projects are recognized and run.

## [0.20.0] - 2026-12-25

App 0.20.0 with daemon and CLI 0.19.0.

### Changed

- Tools → Installers use each project's own installer. On Windows: uv's
  script, `rustup-init.exe` (Rust and Cargo had no command there), Python
  from python.org's install manager, Git for Windows' installer, the
  Symfony CLI's release binary, and pipx through pip. On macOS: python.org's
  package, Apple's Command Line Tools for Git and Symfony's script. The
  Rust, Symfony and Git for Windows downloads are checked against the hash
  the project publishes. winget, Scoop and Homebrew are no longer needed for
  them (Homebrew still is for pipx).
- Windows: the app adds its folder to your user `Path` the first time it
  opens, so `locdev` works in any new terminal, Git Bash included. Settings →
  About removes it, and it stays removed.

### Fixed

- Windows: the CLI and the daemon didn't start without the Visual C++
  runtime (`VCRUNTIME140.dll was not found`); it is now built into them.
- Windows: the `locdev` command failed when the user folder has an accent in
  its name, and changing the `Path` expanded entries such as
  `%USERPROFILE%\bin`. It no longer goes through a `locdev.cmd`.
- Windows: colors show as colors, not as codes like `←[32m`, in the classic
  console.
- Windows: installing over a running LocDev, with the app's installer or with
  `install.ps1`, stops the daemon first instead of failing on the file in use.
  Uninstalling also takes the folder off the `Path`.
- Windows: the empty `python` that opens the Microsoft Store no longer counts
  as Python installed.
- The app stuttered and used the processor while idle: every screen was drawn
  again every few seconds even with nothing new, and the status lights
  animated a shadow on each frame. With the dashboard idle, that work is
  about 10 times smaller.
- Settings no longer freezes the window while it reads or changes the start
  at login.

## [0.19.2] - 2026-11-25

App 0.19.2 with daemon and CLI 0.18.2.

### Added

- The installers have their own artwork, made from the logo: a setup icon
  with a download badge and the welcome and page images on Windows (NSIS
  and MSI), and a window with an arrow to Applications in the macOS `.dmg`.
- Copies installed from the `.deb` or `.rpm` update themselves: the app
  installs the release's package with the system's package tool, which asks
  for your password (`pkexec`). A copy installed before this needs one
  update by hand.
- Tools → Installers: install commands for Python, pipx and Git on Windows
  and macOS.
- New projects from the app go to `~/LocDev/Sites` by default (made on
  first use).
- Removing a site can also move its folder to the trash (an option in the
  dialog, `locdev remove <name> --delete-files`); refused for a folder that
  holds other sites, the home folder or a drive's root.
- A site whose folder is deleted outside LocDev is stopped and removed within
  seconds, with a notification (not one on an unplugged drive or share).

### Changed

- New project: choosing a framework opens its form on a screen of its own;
  when it's done, the site starts by itself and its button shows Running.
- Installers run without the options that skip their questions
  (`--no-interaction` in `laravel new`, Composer and `artisan migrate`,
  `--yes` in `create-next-app` and `create-astro`, `--defaults` in
  `ng new`): what LocDev's choices don't answer, the installer asks in the
  terminal, where its output and errors show.
- Bun installs with its own script (into `~/.bun/bin`) instead of
  `npm install -g`, which needs administrator rights with a system Node.js.
  Rails installs per user when Ruby's gem folder isn't writable.

### Fixed

- Next.js with middleware rewrites, such as next-intl's locale prefix: a
  500 over HTTPS (`Failed to proxy … EPROTO … wrong version number`), or a
  redirect loop (`ERR_TOO_MANY_REDIRECTS`) with a default locale without
  prefix. The dev server now starts with `--hostname localhost` (kept on
  127.0.0.1 by `NODE_OPTIONS=--dns-result-order=ipv4first`), so Next no
  longer proxies those rewrites to itself. Sites saved with the former
  command move to the new one when the daemon starts.
- Clicking a system notification (Linux) opens the app on what it's about,
  as a click in the notification list does: the site's tab, the Mailbox
  message, the update; a summary of several opens the list.
- Switches: clicking a switch's text could toggle another one or none on some
  web engines; the text now toggles its own switch. Selects in New project
  showed the chosen option in English.
- pnpm 11 and later failed to start (`SyntaxError: Invalid or unexpected
  token`): LocDev ran the placeholder its package ships with through
  Node.js. It now installs pnpm's native binary, checked against the
  registry like the package, and installs broken copies again when the
  daemon starts.
- The update notice showed "Invalid Date" next to the version.
- Adding a site: clicking "Start with LocDev" switched "Start it now"
  instead (and clicking a file in a commit selected the first file).
- New project: choosing a framework scrolls to its fields.
- Tools → Installers: the Symfony CLI showed as not installed after its
  installer ran (it moved to `~/.config/symfony-cli/bin`); tools found in
  installers' folders were taken over the runtimes LocDev puts first; the
  list now checks again when an install finishes.
- Texts that showed only in English: frameworks, options and tools in
  New project and Installers, the plan's steps, the secrets vault notice,
  the CLI page, and labels across the website.
- PHP sites opened over HTTPS (Laravel, Symfony, WordPress, Bedrock, plain
  PHP) linked their own assets, fonts and Symfony's toolbar with `http://`,
  which the browser blocked as mixed content. Every PHP site now loads
  LocDev's `auto_prepend_file`, which gives requests that reached the proxy
  over HTTPS the server variables a TLS server sets (`HTTPS`,
  `REQUEST_SCHEME`, `SERVER_PORT`). No project file changes.
- On an HTTPS request, a redirect to `http://` on the same host now points
  to `https://`, so apps with an `http://` URL setting (Bedrock's `WP_HOME`)
  no longer drop the browser back to HTTP.
- Laravel with the Vite helper: on Vite 8.3+ the page loaded its assets from
  `https://127.0.0.1:<port>`, which the Vite certificate didn't cover. The
  certificate now also names `localhost`, `127.0.0.1` and `::1`.
- Nuxt 4.1+: the dev error badge (`/__nuxt_dev__/…`) answered 403 at
  `<site>.test`.
- Django: new projects answered 400 (`DisallowedHost`) at `<site>.test`.
  LocDev now adds `.test` to `ALLOWED_HOSTS` and the proxy's scheme
  (`SECURE_PROXY_SSL_HEADER`) to new projects' settings, under `if DEBUG:`;
  the note for existing projects says what to add.
- ASP.NET Core: static assets answered 500, because `dotnet run
  --no-launch-profile` ran in Production. LocDev sets
  `ASPNETCORE_ENVIRONMENT=Development` unless the site sets it.
- NestJS: creating a project stopped at the Nest CLI's new questions
  (`@nestjs/observe`, agent skills).
- Bedrock: it was detected as plain PHP and served from the project root
  instead of `web/`. It's now a WordPress site served from `web/`, and new
  projects get a `.env` with the site's `WP_HOME`.

## [0.19.1] - 2026-11-24

App 0.19.1 with daemon and CLI 0.18.1.

### Changed

- Site URLs always use `.test`. While `*.test` doesn't resolve yet,
  `<site>.localhost` keeps working as a fallback.

### Fixed

- Windows: when another program (such as Acrylic DNS Proxy) holds port 53,
  the DNS server now names it instead of claiming it needs elevated
  privileges, and Doctor suggests freeing the port.
- Windows: declining the administrator prompt is reported as cancelled
  instead of as a successful change.

## [0.19.0] - 2026-11-24

Initial release. App 0.19.0 with daemon and CLI 0.18.0, for Linux (x86_64
and ARM64), macOS (Apple Silicon and Intel) and Windows, open source under
the Apache-2.0 license.

### Added

#### Foundation

- A daemon (`locdevd`) that owns everything, a CLI (`locdev`) and a desktop
  app (Tauri), all speaking the same protocol. Everything the app does has a
  CLI command, and `locdev` alone opens a full-screen terminal UI (`ctrl+p`
  reaches any page, site or command).
- Native execution with no Docker or WSL required. A reverse proxy (HTTP,
  HTTPS and WebSockets), DNS for `*.test` (systemd-resolved, `/etc/resolver`,
  NRPT on Windows) and a local CA with name constraints, with certificates per
  site and for deeper subdomains. `locdev doctor` checks the whole setup, and
  LocDev can start at login.
- System changes are always shown as a plan and confirmed first. Everything
  LocDev writes carries a marker, and uninstalling removes only that.

#### Sites

- Framework detection from 46 definitions (Laravel, WordPress, Symfony,
  Next.js, Nuxt, Astro, SvelteKit, Vite, NestJS, Django, Flask, FastAPI,
  Rails, Go, Rust, .NET and more). The definitions are signed and can be
  updated without a new release.
- Supervised dev servers with logs, restart with backoff, CPU and memory.
  The Vite helper next to Laravel runs only after you decide, and auxiliary
  processes (queue, Horizon, scheduler, Reverb…) are offered per framework.
- Static sites (`index.html`) on LocDev's own static server: loopback only,
  clean URLs, `404.html`, no Python or Node needed.
- Parked folders: every project inside a parked folder becomes a site and is
  kept in step as projects come and go.
- Per-site subdomains with rules that send them to another port or process
  (`locdev subdomain`, `locdev route`).
- Site tabs with an address bar, a site menu shared by the ⋯ button and the
  right click, and the code editor of your choice (VS Code, Cursor,
  Windsurf, VSCodium, Zed, Sublime Text, JetBrains).
- Request metrics per site (Metrics tab, `locdev metrics`): status classes,
  p50/p95/p99 latency, requests per minute, busiest paths and the latest
  requests, counted by the proxy and kept in memory only.
- Laravel Tinker (Tinker tab, `locdev tinker`): run code or open the
  interactive console with the site's PHP and environment.

#### Runtimes

- Node.js and PHP versions per site (a pin, a default, or the system's),
  plus npm, pnpm, Yarn, Bun and Composer. Downloads are installed only when
  the publisher's checksum matches: Node.js from nodejs.org, and PHP from
  StaticPHP (Linux and macOS) and windows.php.net (Windows).
- Versions already installed are detected (apt, Homebrew, nvm, fnm, PATH),
  and system versions are never removed. The default versions can also run
  in your own terminal (`locdev runtime terminal on`).
- PHP settings per version (memory, uploads, time limits, OPcache…). Each
  change is reviewed as a diff, backed up, checked by PHP and rolled back if
  PHP refuses it.
- PHP extensions: what each PHP on the machine loads and what its extension
  folder holds without loading, and for each site, the extensions it requires
  and the ones its packages recommend (`locdev runtime modules`,
  `locdev runtime extensions`).

#### New projects and tools

- New projects through official installers where available, shown first and
  run in a terminal inside the app: Laravel, Symfony, Bedrock, WordPress,
  Next.js, Vite, Vue, Angular, Nuxt, Astro, SvelteKit, NestJS, Django,
  Flask, FastAPI, Rust (Axum, Actix Web), Rails and ASP.NET Core. Optionally
  a database is created and the folder registered as a site. Stacks without a
  suitable generator receive minimal initial files.
- Laravel asks the same questions as `laravel new`, in the same order: a
  starter kit or not, the stack, the authentication provider, single-file
  Livewire components and teams.
- Installers inside the app: PHP, Composer, Node.js and pnpm as verified
  runtimes, and the Laravel installer, Symfony CLI, Bun, uv, Poetry, rustup,
  WP-CLI, Git and the .NET SDK with each publisher's documented command for
  your system.

#### Services and data

- Managed instances of PostgreSQL, MariaDB, MySQL, MongoDB, Redis and Valkey,
  each with its own data, port, logs and backups. Downloads are verified with
  the publisher's SHA-256. Other versions (MySQL 8.0 and 8.4, Redis, more
  PostgreSQL and MongoDB) can be installed from the app through Homebrew, apt
  or winget.
- Database Manager (`locdev db`): tables, rows, SQL with checks on
  destructive statements, and a Redis/Valkey key browser. Credentials stay in
  the daemon.
- Shared environment variables and secrets, injected into the sites'
  processes without editing `.env`, with an encrypted vault.
- Mailbox: a capture-only SMTP server on loopback, wired per framework.
- Email Studio: templates, Mailables and components edited visually, with
  Blade outside managed blocks kept byte for byte, plus previews and history.
- Config Files: the project's config files with forms for known options
  (JSON and JS/TS edited without running project code), history and
  analysis.

#### Code, CI and deploys

- Git in the app: changes, commits, branches, worktrees (each branch as its
  own site), stashes and remotes. Destructive operations show what is lost,
  ask for a confirmation phrase (and an optional password) and back up first.
- GitHub: the account in the system keyring, plus issues, pull requests and
  workflow runs.
- GitHub Actions builder: templates per stack, a visual editor and YAML.
  Every workflow is checked for security and community practices, with
  fixes. actionlint can be installed from the app, and local versions of
  each workflow are kept.
- Dependencies: updates, compatibility and vulnerabilities (OSV), with update
  plans you confirm.
- Deploy assistant (platforms ranked by fit, readiness checks,
  `render.yaml`/`netlify.toml`), and Vercel and Netlify deploys, rollbacks and
  logs through their public APIs.
- Tunnels: share a running site through a Cloudflare Quick Tunnel, optionally
  protected by e-mail.

#### Debugging and the app

- Debug Center: exceptions, error logs, HTTP 5xx answers, process failures
  and PHP `dump()`/`dd()` from every site, grouped into problems with likely
  causes, and recognizable secrets hidden before anything is stored.
- Background jobs and notifications (in the app, in the system and as a dot
  on the tray icon), with offline mode and settings for each automation.
- The app in Portuguese (Brazil), English, Spanish and Japanese, with light
  and dark themes, its own title bar and scrollbars, keyboard shortcuts you
  can change, and WCAG 2.2 AA accessibility checked on every screen.
- Updates checked against LocDev's GitHub releases and installed only when
  you choose, signed with LocDev's release key. A standalone CLI with
  `install.sh`/`install.ps1` that check `SHA256SUMS`.
- The documentation site in four languages, with tutorials, a CLI reference
  generated from the code and a comparison with other tools checked against
  the repository.
