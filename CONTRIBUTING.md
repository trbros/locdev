# Contributing to LocDev

You can help by reproducing a problem on your OS, adding a framework definition, translating a page or improving the desktop app. See the [contribution guide](https://locdev.app/en/contribute) and [Code of Conduct](CODE_OF_CONDUCT.md).

## Report a problem

Search the [issue tracker](https://github.com/trbros/locdev/issues) first. Include your LocDev version, OS, architecture, steps to reproduce, expected result and actual behaviour. Say whether you used the CLI, terminal UI or desktop app. For a detection problem, share a minimal project layout and the command that starts it.

Remove credentials, private paths and tokens from logs. Report vulnerabilities through the [private security channel](https://locdev.app/en/security).

## Work on a local copy

Install Git, stable Rust, Node.js 22.18 or newer, pnpm and the [build tools for your OS](README.md#development). [Fork LocDev](https://github.com/trbros/locdev/fork), replace `YOUR-USERNAME` below and choose a branch name for your change.

```sh
git clone https://github.com/YOUR-USERNAME/locdev.git
cd locdev
git switch -c fix/framework-detection
```

The daemon owns the business logic. The [CLI and terminal UI](apps/locdev) and [desktop app](apps/desktop) communicate with it over local IPC. For a change to shared behaviour, start in [crates](crates).

For interface work, run these commands in [apps/desktop](apps/desktop) to use the simulated daemon in a browser.

```sh
pnpm install
pnpm dev
```

For a real desktop session, quit the installed app from its tray icon and run `locdev stop` first. Set `LOCDEV_HOME` to an empty directory to isolate development data. The development daemon still uses the same ports. Run `pnpm tauri dev` from `apps/desktop`. When finished, stop the daemon with `./target/debug/locdev stop` from the repository root.

## Check your change

- **Rust** — Run `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` at the root. Add a regression test for the behaviour you fixed.
- **Desktop** — In `apps/desktop`, run `pnpm typecheck` and `pnpm test:i18n`. For interaction changes, also check the affected flow with `pnpm test:ui` and `pnpm test:a11y`.
- **Documentation** — Follow the [website setup](apps/docs/README.md) in `apps/docs`. Include the page and locale when proposing a translation.
- **Across components** — On Linux or macOS, see [Makefile](Makefile) for `make setup` and `make check`.

## Send a pull request

Push your branch to your fork and [open a pull request](https://github.com/trbros/locdev/compare) against `main`. Explain the problem and how to verify the fix. Link the issue if there is one. List the checks and platforms you tested, and mention any changes to ports, DNS, certificate trust or stored data. For UI changes, include a screenshot with sample data.

See the [Apache 2.0 license](LICENSE) and [contributors](CONTRIBUTORS.md).
