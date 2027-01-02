<!-- Read [Contributing](https://github.com/trbros/locdev/blob/main/CONTRIBUTING.md) and [Code of Conduct](https://github.com/trbros/locdev/blob/main/CODE_OF_CONDUCT.md). Remove tokens, private hostnames, home paths, certificates, database dumps and .env contents. -->

## What changed and why

<!-- Link the issue if applicable (Fixes #123). Explain the problem, the change and any compatibility impact. -->

## How to verify

<!-- Give reproducible steps, expected and observed results. Include OS, architecture, runtime and interface. Mention any changes to local services. -->

## Validation

<!-- Keep relevant checks only. Mark a box after completing every item on that line. Note partial runs, failures and anything left to CI below. -->

- [ ] Reviewed the diff for unrelated files, private data and credentials.
- [ ] Added or updated regression tests for changed behaviour, or explained why tests do not apply.

### Rust, CLI and frameworks

- [ ] At the root, ran `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `cargo build`.
- [ ] For detection or CLI changes, tested representative projects and false positives. Ran `cargo test -p locdev-frameworks` for definitions and refreshed affected catalogs with `make cli-catalog` when needed.
- [ ] Documented changes to ports, DNS, CA trust, stored data or upgrade behaviour. Used an isolated `LOCDEV_HOME` for real daemon tests.

### Desktop and site

- [ ] In `apps/desktop`, ran `pnpm format:check`, `pnpm typecheck`, `node --test "scripts/tests/*.test.mjs"`, `pnpm test:i18n` and `pnpm build`.
- [ ] For UI changes, ran `pnpm test:ui` and `pnpm test:a11y` with Playwright Chromium. Attached screenshots and identified the simulated or real daemon.
- [ ] For Tauri changes, checked sidecars, desktop Clippy and `cargo test -p locdev-desktop --features tauri/custom-protocol` using the desktop job's setup.
- [ ] In `apps/docs`, followed the [site setup](https://github.com/trbros/locdev/blob/main/apps/docs/README.md) and ran `pnpm biome ci --diagnostic-level=error`, `pnpm typecheck`, `pnpm test`, `pnpm check:comparison`, `pnpm check:routes` and `pnpm build`.
- [ ] Ran `node ../../.github/scripts/licenses.mjs` from each affected app directory.

### Packages and CI

- [ ] For `packages/subdomains`, ran `node --test` in `js/`, `python3 -m unittest` in `python/` and `php php/test.php` from the package root.
- [ ] For `packages/storage`, checked JS and Python against the SDKs, PHP syntax and Go formatting as in the Packages job.

See [CI](https://github.com/trbros/locdev/blob/main/.github/workflows/ci.yml) for setup, platform builds and install smoke tests. Review applicable [security jobs](https://github.com/trbros/locdev/blob/main/.github/workflows/security.yml) for cargo-deny, audits, workflows and installers, plus CodeQL. `make check` runs a local subset on Linux and macOS.

## Results and remaining gaps

<!-- Summarize local results, platforms tested, CI-only checks and any skipped steps with reasons. Include redacted evidence when useful. -->
