# Installation

## Installers

Every version ships installers for the three platforms and a `SHA256SUMS` file to check the downloads. The site's [Download](/download) page opens on your system, with the latest version's files; the [Changelog](/changelog) shows what each version has. To build it yourself, see the source below.

| Platform | Files                                       | Notes                                                           |
| -------- | ------------------------------------------- | --------------------------------------------------------------- |
| Linux    | `.deb`, `.rpm`, `.AppImage` (x86_64, ARM64) | `.deb` and `.rpm` install `locdev` and `locdevd` in `/usr/bin`. |
| macOS    | `.dmg` (Apple Silicon and Intel)            | Requires macOS 11 or newer.                                     |
| Windows  | `.msi` and NSIS installer                   | NSIS installs per user, without administrator rights.           |

The app includes the daemon and the CLI: they're installed next to the executable, and the app starts the daemon by itself the first time it opens.

> [!WARNING]
> Until the binaries are signed, macOS (Gatekeeper) and Windows (SmartScreen) show a warning on first run. Check the hash against `SHA256SUMS` before going on.

```bash
# check a download
sha256sum -c SHA256SUMS --ignore-missing
```

To remove LocDev, see the command for each system in [Uninstalling](/docs/uninstalling).

### CLI only

To use it from the terminal only, each version ships `locdev-<version>-<target>.tar.gz` (Linux x86_64 and ARM64, macOS Apple Silicon and Intel) and `.zip` (Windows) with `locdev` and `locdevd`, without the app. The install scripts download your platform's archive, check its SHA-256 against the version's `SHA256SUMS` and copy both programs to a folder of yours, without administrator rights:

```bash
# Linux and macOS: installs into ~/.local/bin (LOCDEV_INSTALL_DIR changes it)
curl -fsSL https://github.com/trbros/locdev/releases/latest/download/install.sh | sh
```

```powershell
# Windows: installs into %LOCALAPPDATA%\LocDev\cli and adds it to the user Path
irm https://github.com/trbros/locdev/releases/latest/download/install.ps1 | iex
```

`LOCDEV_VERSION=v0.8.0` pins a version. Without the scripts, unpack the archive and put `locdev` and `locdevd` together in a folder on your `PATH`.

### The CLI inside the app

The app ships the same CLI. The `.deb` and `.rpm` already put it in `/usr/bin`; with the other formats, **Settings → About → command line** shows the bundled CLI's version and an **Add locdev to the terminal** button, which creates a small per-user script (`~/.local/bin/locdev`). On Windows the app adds its own folder to your user `Path` the first time it opens, so `locdev` works in any new terminal. The same button removes it, and the app doesn't add it again; a `locdev` that isn't LocDev's is never replaced.

## Optional dependencies

- **Linux, Chrome and Firefox:** for these browsers to trust the local CA, install `certutil` (package `libnss3-tools` on Debian/Ubuntu, `nss-tools` on Fedora).
- **Runtimes:** LocDev uses the PHP, Node and package managers already on the machine, and also installs verified versions per site ([Runtimes](/docs/runtimes)). `doctor` shows what it found.

## From source

To build from source you need Git, stable Rust ([rustup](https://rustup.rs)), Node.js 22.18+, pnpm (`npm install -g pnpm`; it switches to the version in each `package.json` by itself) and your system's build tools:

```bash
# Linux (Debian, Ubuntu)
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev

# macOS
xcode-select --install

# Windows: install the "Desktop development with C++" workload
# https://visualstudio.microsoft.com/visual-cpp-build-tools/
```

Run the app from source. If LocDev is installed, quit it from its tray icon (closing the window isn't enough) and run `locdev stop` first: both use the same ports and data.

```bash
git clone https://github.com/trbros/locdev.git
cd locdev/apps/desktop
pnpm install
pnpm tauri dev                     # the first time takes several minutes
pnpm tauri build                   # installers for your system, in target/release/bundle
```

`pnpm tauri dev` builds the daemon and the CLI, then the app, and opens its window. Keep the terminal open; `Ctrl+C` closes the app. The daemon goes on serving your sites: `./target/debug/locdev stop`, from the root of the repository, stops it. On Windows, stop it before building again, because a running program can't be replaced.

The [README](https://github.com/trbros/locdev#development) has the packages for Fedora and Arch and the other commands.
