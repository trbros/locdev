//! The programs starters need, where to find them and how to get them.
//! LocDev installs runtimes itself (verified downloads, see Runtimes); other
//! tools have their publisher's documented install command for this OS
//! (checked 2026-12-25 on each tool's install page), run in the app's
//! terminal after the user sees it, or a link when there is none. The
//! publisher's own installer comes before a package manager's copy. The
//! commands are constants: nothing in them comes from the user.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use locdev_core::process::command;
use locdev_core::scaffold::{Starter, Step, Tool, ToolInstall};

struct Def {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    docs: &'static str,
    programs: &'static [&'static str],
    install: Install,
}

enum Install {
    Runtime(&'static str),
    /// The first command for this OS; run in the user's home.
    Commands(&'static [Cmd]),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Os {
    Any,
    Windows,
    /// Linux and macOS.
    Unix,
    Mac,
}

struct Cmd {
    os: Os,
    program: &'static str,
    args: &'static [&'static str],
}

const fn cmd(os: Os, program: &'static str, args: &'static [&'static str]) -> Cmd {
    Cmd { os, program, args }
}

impl Os {
    fn here(self) -> bool {
        match self {
            Os::Any => true,
            Os::Windows => cfg!(windows),
            Os::Unix => cfg!(unix),
            Os::Mac => cfg!(target_os = "macos"),
        }
    }
}

/// The command for this OS, if the tool has one.
fn command_here(install: &Install) -> Option<&'static Cmd> {
    match install {
        Install::Commands(cmds) => cmds.iter().find(|c| c.os.here()),
        _ => None,
    }
}

/// A PowerShell script: `powershell -Command`, in the step's terminal.
/// ByPass is what uv documents; the others don't mind it.
const fn powershell(args: &'static [&'static str; 5]) -> Cmd {
    cmd(Os::Windows, "powershell", args)
}

/// Rust's installer for Windows, checked against the hash rust-lang.org
/// publishes next to it; it asks its questions in the terminal.
const RUSTUP_WINDOWS: Cmd = powershell(&[
    "-NoProfile",
    "-ExecutionPolicy",
    "ByPass",
    "-Command",
    "$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'; \
     $url = 'https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe'; \
     $exe = Join-Path $env:TEMP 'rustup-init.exe'; \
     Invoke-WebRequest $url -OutFile $exe -UseBasicParsing; \
     $sum = (Invoke-RestMethod ($url + '.sha256')).Trim().Substring(0, 64); \
     if ((Get-FileHash $exe).Hash -ne $sum) { throw 'rustup-init.exe is not the published file' }; \
     & $exe; exit $LASTEXITCODE",
]);

const RUSTUP_UNIX: Cmd = cmd(
    Os::Unix,
    "sh",
    &[
        "-c",
        "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh",
    ],
);

const DEFS: &[Def] = &[
    Def {
        id: "php",
        name: "PHP",
        description: "Runs Laravel, Symfony and WordPress.",
        docs: "https://www.php.net/downloads",
        programs: &["php"],
        install: Install::Runtime("php"),
    },
    Def {
        id: "composer",
        name: "Composer",
        description: "PHP's package manager; creates Laravel, Symfony and Bedrock projects.",
        docs: "https://getcomposer.org/download/",
        programs: &["composer"],
        install: Install::Runtime("composer"),
    },
    Def {
        id: "laravel",
        name: "Laravel installer",
        description: "`laravel new`, with starter kits, testing and database choices.",
        docs: "https://laravel.com/docs/installation#installing-php",
        programs: &["laravel"],
        install: Install::Commands(&[cmd(
            Os::Any,
            "composer",
            &["global", "require", "laravel/installer"],
        )]),
    },
    Def {
        id: "symfony",
        name: "Symfony CLI",
        description: "`symfony new`; Composer works without it.",
        docs: "https://symfony.com/download",
        programs: &["symfony"],
        install: Install::Commands(&[
            // The release's own binary, checked against its checksums.txt,
            // in the folder Symfony's script uses.
            powershell(&[
                "-NoProfile",
                "-ExecutionPolicy",
                "ByPass",
                "-Command",
                "$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'; \
                 $base = 'https://github.com/symfony-cli/symfony-cli/releases/latest/download/'; \
                 $name = 'symfony-cli_windows_amd64.zip'; $zip = Join-Path $env:TEMP $name; \
                 $sums = Join-Path $env:TEMP 'symfony-cli_checksums.txt'; \
                 Invoke-WebRequest ($base + $name) -OutFile $zip -UseBasicParsing; \
                 Invoke-WebRequest ($base + 'checksums.txt') -OutFile $sums -UseBasicParsing; \
                 $line = Get-Content $sums | Where-Object { $_.EndsWith(' ' + $name) }; \
                 if (-not $line -or (Get-FileHash $zip).Hash -ne $line.Substring(0, 64)) \
                 { throw 'symfony-cli is not the published file' }; \
                 $bin = Join-Path $HOME '.symfony5\\bin'; \
                 Expand-Archive $zip $bin -Force; & (Join-Path $bin 'symfony.exe') version",
            ]),
            cmd(
                Os::Unix,
                "bash",
                &[
                    "-c",
                    "curl -sS https://get.symfony.com/cli/installer | bash",
                ],
            ),
        ]),
    },
    Def {
        id: "node",
        name: "Node.js",
        description: "Runs the JavaScript starters and front-end builds.",
        docs: "https://nodejs.org/en/download",
        programs: &["node"],
        install: Install::Runtime("node"),
    },
    Def {
        id: "npm",
        name: "npm",
        description: "Comes with Node.js.",
        docs: "https://docs.npmjs.com/downloading-and-installing-node-js-and-npm",
        programs: &["npm"],
        install: Install::Runtime("node"),
    },
    Def {
        id: "pnpm",
        name: "pnpm",
        description: "Fast, disk-efficient package manager.",
        docs: "https://pnpm.io/installation",
        programs: &["pnpm"],
        install: Install::Runtime("pnpm"),
    },
    Def {
        id: "bun",
        name: "Bun",
        description: "JavaScript runtime and package manager.",
        docs: "https://bun.com/docs/installation",
        programs: &["bun"],
        // Bun's own installers (into ~/.bun/bin). `npm install -g` lands in
        // the global prefix of whichever Node comes first: /usr for a system
        // Node (fails without sudo), or one LocDev Node version only.
        install: Install::Commands(&[
            cmd(
                Os::Windows,
                "powershell",
                &[
                    "-NoProfile",
                    "-Command",
                    "irm https://bun.com/install.ps1 | iex",
                ],
            ),
            cmd(
                Os::Unix,
                "bash",
                &["-c", "curl -fsSL https://bun.com/install | bash"],
            ),
        ]),
    },
    Def {
        id: "python",
        name: "Python",
        description: "Runs Django, Flask and FastAPI; each project gets its own virtual environment.",
        docs: "https://www.python.org/downloads/",
        programs: &["python3", "python"],
        // Linux: the distribution's package (needs administrator rights).
        install: Install::Commands(&[
            // python.org's install manager (it keeps itself up to date),
            // then the current Python.
            powershell(&[
                "-NoProfile",
                "-ExecutionPolicy",
                "ByPass",
                "-Command",
                "$ErrorActionPreference = 'Stop'; \
                 Add-AppxPackage -AppInstallerFile https://www.python.org/ftp/python/pymanager/pymanager.appinstaller; \
                 & (Join-Path $env:LOCALAPPDATA 'Microsoft\\WindowsApps\\pymanager.exe') install default; \
                 exit $LASTEXITCODE",
            ]),
            // python.org's package for the current stable version, opened in
            // macOS's Installer (which checks its signature).
            cmd(
                Os::Mac,
                "bash",
                &[
                    "-c",
                    "set -e -o pipefail; \
                     url=$(curl -fsSL https://www.python.org/downloads/macos/ \
                     | grep -oE 'https://www.python.org/ftp/python/3[.][0-9]+[.][0-9]+/python-3[.][0-9]+[.][0-9]+-macos11[.]pkg' \
                     | sort -t. -k4,4n -k5,5n | tail -n 1); \
                     pkg=$(mktemp -d)/python.pkg; curl -fL -o \"$pkg\" \"$url\"; open -W \"$pkg\"",
                ],
            ),
        ]),
    },
    Def {
        id: "uv",
        name: "uv",
        description: "Fast Python package and project manager; optional.",
        docs: "https://docs.astral.sh/uv/getting-started/installation/",
        programs: &["uv"],
        install: Install::Commands(&[
            powershell(&[
                "-NoProfile",
                "-ExecutionPolicy",
                "ByPass",
                "-Command",
                "irm https://astral.sh/uv/install.ps1 | iex",
            ]),
            cmd(
                Os::Unix,
                "sh",
                &["-c", "curl -LsSf https://astral.sh/uv/install.sh | sh"],
            ),
        ]),
    },
    Def {
        id: "pipx",
        name: "pipx",
        description: "Installs Python command-line tools in their own environments; optional.",
        docs: "https://pipx.pypa.io/stable/installation/",
        programs: &["pipx"],
        // pipx's page: pip on Windows (or Scoop), Homebrew on macOS; Linux:
        // the distribution's package.
        install: Install::Commands(&[
            cmd(
                Os::Windows,
                "python",
                &["-m", "pip", "install", "--user", "pipx"],
            ),
            cmd(Os::Mac, "brew", &["install", "pipx"]),
        ]),
    },
    Def {
        id: "poetry",
        name: "Poetry",
        description: "Python dependency management and packaging; optional.",
        docs: "https://python-poetry.org/docs/#installation",
        programs: &["poetry"],
        // The official installer (pipx, listed first, isn't always there).
        install: Install::Commands(&[
            cmd(
                Os::Windows,
                "powershell",
                &[
                    "-NoProfile",
                    "-Command",
                    "(Invoke-WebRequest -Uri https://install.python-poetry.org -UseBasicParsing).Content | py -",
                ],
            ),
            cmd(
                Os::Unix,
                "sh",
                &[
                    "-c",
                    "curl -sSL https://install.python-poetry.org | python3 -",
                ],
            ),
        ]),
    },
    Def {
        id: "cargo",
        name: "Cargo",
        description: "Rust's build tool and package manager; creates the Axum and Actix Web starters.",
        docs: "https://www.rust-lang.org/tools/install",
        programs: &["cargo"],
        // Cargo comes with rustup.
        install: Install::Commands(&[RUSTUP_WINDOWS, RUSTUP_UNIX]),
    },
    Def {
        id: "rustup",
        name: "rustup",
        description: "Installs and updates Rust toolchains (and Cargo with them).",
        docs: "https://rustup.rs/",
        programs: &["rustup"],
        install: Install::Commands(&[RUSTUP_WINDOWS, RUSTUP_UNIX]),
    },
    Def {
        id: "wp",
        name: "WP-CLI",
        description: "WordPress's command line; downloads WordPress for new projects.",
        docs: "https://wp-cli.org/#installing",
        programs: &["wp"],
        // WP-CLI's handbook, "Installing via Composer", also its Windows route.
        install: Install::Commands(&[cmd(
            Os::Any,
            "composer",
            &["global", "require", "wp-cli/wp-cli-bundle"],
        )]),
    },
    Def {
        id: "git",
        name: "Git",
        description: "Version control; starters can initialize a repository.",
        docs: "https://git-scm.com/downloads",
        programs: &["git"],
        install: Install::Commands(&[
            // Git for Windows' installer from its latest release (the winget
            // package isn't the project's), with its default choices.
            powershell(&[
                "-NoProfile",
                "-ExecutionPolicy",
                "ByPass",
                "-Command",
                "$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'; \
                 $release = Invoke-RestMethod https://api.github.com/repos/git-for-windows/git/releases/latest; \
                 $asset = $release.assets | Where-Object { $_.name -match '^Git-[0-9.]+-64-bit[.]exe$' } \
                 | Select-Object -First 1; \
                 $exe = Join-Path $env:TEMP $asset.name; \
                 Invoke-WebRequest $asset.browser_download_url -OutFile $exe -UseBasicParsing; \
                 if ('sha256:' + (Get-FileHash $exe).Hash -ne $asset.digest) \
                 { throw 'the installer is not the published file' }; \
                 $setup = Start-Process $exe '/SILENT /NORESTART' -Wait -PassThru; exit $setup.ExitCode",
            ]),
            // Apple's own build, in the Command Line Tools.
            cmd(Os::Mac, "xcode-select", &["--install"]),
        ]),
    },
    Def {
        id: "rails",
        name: "Rails",
        description: "`rails new`; needs Ruby.",
        docs: "https://guides.rubyonrails.org/install_ruby_on_rails.html",
        programs: &["rails"],
        // A system Ruby's gem folder (/var/lib/gems) needs sudo: there it's a
        // per-user install (~/.local/share/gem or ~/.gem, see extra_dirs).
        install: Install::Commands(&[
            cmd(Os::Windows, "gem", &["install", "rails"]),
            cmd(
                Os::Unix,
                "sh",
                &[
                    "-c",
                    "if [ -w \"$(gem env gemdir)\" ]; then gem install rails; else gem install --user-install rails; fi",
                ],
            ),
        ]),
    },
    Def {
        id: "dotnet",
        name: ".NET SDK",
        description: "`dotnet new` for ASP.NET Core.",
        docs: "https://dotnet.microsoft.com/download",
        programs: &["dotnet"],
        // The current LTS (10). On Windows the winget package is Microsoft's.
        install: Install::Commands(&[
            cmd(
                Os::Windows,
                "winget",
                &["install", "Microsoft.DotNet.SDK.10"],
            ),
            cmd(
                Os::Unix,
                "bash",
                &[
                    "-c",
                    "curl -sSL https://dot.net/v1/dotnet-install.sh | bash /dev/stdin --channel LTS",
                ],
            ),
        ]),
    },
];

/// Folders besides PATH where installers land: Composer's global `bin`
/// (the Laravel installer), Bun's, rustup's and the user's local bin.
pub fn extra_dirs(home: &Path) -> Vec<PathBuf> {
    let mut dirs = vec![
        home.join(".config/composer/vendor/bin"),
        home.join(".composer/vendor/bin"),
        home.join(".bun/bin"),
        home.join(".cargo/bin"),
        home.join(".local/bin"),
        // Symfony CLI's (now and before) and dotnet-install's folders.
        home.join(".config/symfony-cli/bin"),
        home.join(".symfony5/bin"),
        home.join(".dotnet"),
        home.join("scoop/shims"),
    ];
    // Per-user gems (`gem install --user-install`): one folder per Ruby.
    for base in [home.join(".local/share/gem/ruby"), home.join(".gem/ruby")] {
        if let Ok(entries) = std::fs::read_dir(&base) {
            let mut found: Vec<PathBuf> = entries
                .flatten()
                .map(|e| e.path().join("bin"))
                .filter(|bin| bin.is_dir())
                .collect();
            found.sort();
            dirs.extend(found.into_iter().rev());
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        // winget's links for portable packages.
        dirs.push(PathBuf::from(local).join("Microsoft/WinGet/Links"));
    }
    // Machine-wide installs land here; the daemon's PATH predates them.
    if cfg!(windows) {
        dirs.push(PathBuf::from("C:/Program Files/Git/cmd"));
        dirs.push(PathBuf::from("C:/Program Files/dotnet"));
    }
    if let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) {
        dirs.push(appdata.join("Composer/vendor/bin"));
        // `pip install --user` (pipx): one folder per Python version.
        if let Ok(entries) = std::fs::read_dir(appdata.join("Python")) {
            dirs.extend(
                entries
                    .flatten()
                    .map(|e| e.path().join("Scripts"))
                    .filter(|scripts| scripts.is_dir()),
            );
        }
    }
    dirs
}

/// Finds `program` on `path` (`.exe`/`.cmd`/`.bat` on Windows).
pub fn find(program: &str, path: &str) -> Option<PathBuf> {
    let extensions: &[&str] = if cfg!(windows) {
        &[".exe", ".cmd", ".bat"]
    } else {
        &[""]
    };
    std::env::split_paths(path).find_map(|dir| {
        extensions
            .iter()
            .map(|ext| dir.join(format!("{program}{ext}")))
            .find(|candidate| candidate.is_file())
    })
}

/// The first line of `program --version`, or nothing after 5 seconds.
fn version(program: &Path, path: &str) -> Option<String> {
    let mut child = command(program)
        .arg("--version")
        .env("PATH", path)
        .env("NO_COLOR", "1")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() < Duration::from_secs(5) => {
                std::thread::sleep(Duration::from_millis(40));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let mut out = String::new();
    child.stdout.take()?.read_to_string(&mut out).ok()?;
    let line = out.lines().map(str::trim).find(|l| !l.is_empty())?;
    Some(strip_ansi(line).chars().take(80).collect())
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Windows puts `python.exe` and `python3.exe` here before any Python is
/// installed: they only open the Store, and have no version to tell.
fn is_store_alias(program: &Path) -> bool {
    program
        .parent()
        .is_some_and(|dir| dir.ends_with("Microsoft/WindowsApps"))
}

/// Every tool, found on `path` (already with LocDev's runtimes first and
/// [`extra_dirs`]). Runs `--version` for the ones found: blocking.
pub fn tools(path: &str, home: &Path, starters: &[Starter]) -> Vec<Tool> {
    DEFS.iter()
        .map(|def| {
            let found = def.programs.iter().find_map(|p| {
                let program = find(p, path)?;
                let version = version(&program, path);
                (version.is_some() || !is_store_alias(&program)).then_some((program, version))
            });
            let (found, version) = found.unzip();
            let used_by = starters
                .iter()
                .filter(|s| {
                    s.methods.iter().any(|m| m.tool == def.id)
                        || (def.id == "php" && s.family == "php")
                })
                .map(|s| s.name.clone())
                .collect();
            Tool {
                id: def.id.into(),
                name: def.name.into(),
                description: def.description.into(),
                docs: def.docs.into(),
                installed: found.is_some(),
                version: version.flatten(),
                path: found,
                install: match def.install {
                    Install::Runtime(runtime) => Some(ToolInstall::Runtime {
                        runtime: runtime.into(),
                    }),
                    _ => install_steps(def.id, home).map(|steps| ToolInstall::Command { steps }),
                },
                used_by,
            }
        })
        .collect()
}

/// Each tool's id, name and description: what the app shows and translates
/// (committed as `apps/desktop/src/generated/tools.json`).
pub fn descriptions() -> Vec<serde_json::Value> {
    DEFS.iter()
        .map(|d| serde_json::json!({ "id": d.id, "name": d.name, "description": d.description }))
        .collect()
}

/// The install steps of a tool LocDev can install by command.
pub fn install_steps(id: &str, home: &Path) -> Option<Vec<Step>> {
    let def = DEFS.iter().find(|d| d.id == id)?;
    let cmd = command_here(&def.install)?;
    Some(vec![Step {
        label: format!("Install {}", def.name),
        program: cmd.program.into(),
        args: cmd.args.iter().map(|a| (*a).to_string()).collect(),
        cwd: home.to_path_buf(),
        env: Vec::new(),
    }])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installs_are_fixed_official_commands() {
        let home = Path::new("/home/u");
        for def in DEFS {
            if let Install::Commands(cmds) = &def.install {
                assert!(!cmds.is_empty(), "{}", def.id);
                for c in *cmds {
                    // Only installers and package managers, never free text.
                    assert!(
                        [
                            "composer",
                            "npm",
                            "gem",
                            "winget",
                            "python",
                            "xcode-select",
                            "brew",
                            "sh",
                            "bash",
                            "powershell"
                        ]
                        .contains(&c.program),
                        "{}: {}",
                        def.id,
                        c.program
                    );
                    for a in c.args {
                        assert!(a.contains("https://") || !a.contains("://"), "{a}");
                    }
                }
            }
        }
        // Everything that has a command for every OS gets steps here.
        for id in [
            "laravel", "symfony", "bun", "uv", "poetry", "cargo", "rustup", "wp", "rails", "dotnet",
        ] {
            assert!(install_steps(id, home).is_some(), "{id}");
        }
        // Bun through its own installer, never `npm install -g`.
        assert!(
            !install_steps("bun", home).unwrap()[0]
                .display()
                .contains("npm")
        );
        assert!(
            install_steps("php", home).is_none(),
            "runtimes install as runtimes"
        );
    }
}
