//! Adding packages with the project's own manager. Names and versions are
//! checked to be exactly that, so nothing here can become a URL, a path, a
//! Git address or a flag: what installs comes from the registry.

use std::path::Path;

use locdev_core::model::RuntimeKind;
use locdev_core::packages::Registry;

use crate::local;
use crate::update::{Command, yarn_berry};

/// A package with the version that was reviewed.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Exact {
    pub name: String,
    pub version: String,
    /// This version and no newer one; otherwise the range the manager
    /// usually writes, which starts at it.
    pub pinned: bool,
}

#[derive(Debug, Default)]
pub struct Steps {
    pub commands: Vec<Command>,
    /// Files expected to change.
    pub files: Vec<String>,
    /// Lines for `requirements.txt`, which pip doesn't write.
    pub requirements: Vec<String>,
    pub warnings: Vec<String>,
}

fn words(name: &str, extra: &str) -> bool {
    !name.is_empty()
        && name.len() <= 214
        && name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
}

pub fn valid_name(registry: Registry, name: &str) -> bool {
    match registry {
        Registry::Npm => match name.strip_prefix('@') {
            Some(scoped) => scoped
                .split_once('/')
                .is_some_and(|(scope, name)| words(scope, "-_.") && words(name, "-_.")),
            None => words(name, "-_."),
        },
        Registry::Packagist => name
            .split_once('/')
            .is_some_and(|(vendor, name)| words(vendor, "-_.") && words(name, "-_.")),
        Registry::Go => {
            let host = name.split('/').next().unwrap_or("");
            host.contains('.')
                && name.split('/').all(|part| words(part, "-_.~"))
                && !name.contains("..")
        }
        _ => words(name, "-_."),
    }
}

pub fn valid_version(version: &str) -> bool {
    words(version, "-_.+!")
}

fn has(root: &Path, file: &str) -> bool {
    root.join(file).is_file()
}

fn read(root: &Path, file: &str) -> String {
    std::fs::read_to_string(root.join(file)).unwrap_or_default()
}

fn dotnet_project(root: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| {
            [".csproj", ".fsproj", ".vbproj"]
                .iter()
                .any(|x| n.ends_with(x))
        })
        .collect();
    found.sort();
    found
}

/// The registries the project's files ask for, the main one first.
pub fn registries(root: &Path) -> Vec<Registry> {
    let python = ["pyproject.toml", "requirements.txt", "Pipfile", "manage.py"];
    let checks = [
        (Registry::Packagist, has(root, "composer.json")),
        (Registry::Pypi, python.iter().any(|f| has(root, f))),
        (Registry::Rubygems, has(root, "Gemfile")),
        (Registry::Crates, has(root, "Cargo.toml")),
        (Registry::Go, has(root, "go.mod")),
        (Registry::Nuget, !dotnet_project(root).is_empty()),
        // Last: many PHP, Python and Ruby apps have one for their assets.
        (Registry::Npm, has(root, "package.json")),
    ];
    checks
        .into_iter()
        .filter_map(|(registry, found)| found.then_some(registry))
        .collect()
}

/// Names the project already declares, as far as LocDev reads its files.
pub fn declared(root: &Path, registry: Registry) -> Vec<String> {
    let lines = |file: &str| -> Vec<String> { read(root, file).lines().map(Into::into).collect() };
    match registry {
        Registry::Npm | Registry::Packagist => {
            let local = local::read(root);
            local.packages.into_iter().map(|p| p.name).collect()
        }
        Registry::Pypi => ["requirements.txt", "pyproject.toml", "Pipfile"]
            .iter()
            .flat_map(|f| lines(f))
            .filter_map(|l| {
                let name: String = l
                    .trim()
                    .trim_start_matches(['"', '\''])
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || "-_.".contains(*c))
                    .collect();
                (!name.is_empty()).then(|| normal(&name))
            })
            .collect(),
        Registry::Rubygems => lines("Gemfile")
            .iter()
            .filter_map(|l| {
                let rest = l.trim().strip_prefix("gem ")?.trim_start();
                Some(
                    rest.trim_start_matches(['"', '\''])
                        .split(['"', '\''])
                        .next()?
                        .into(),
                )
            })
            .collect(),
        Registry::Crates => lines("Cargo.toml")
            .iter()
            .filter_map(|l| Some(l.split_once('=')?.0.trim().split('.').next()?.into()))
            .collect(),
        Registry::Go => lines("go.mod")
            .iter()
            .filter_map(|l| {
                let l = l.trim().trim_start_matches("require ");
                Some(l.split_once(' ')?.0.into())
            })
            .collect(),
        Registry::Nuget => dotnet_project(root)
            .iter()
            .flat_map(|f| lines(f))
            .filter_map(|l| Some(l.split("Include=\"").nth(1)?.split('"').next()?.to_string()))
            .collect(),
    }
}

/// PyPI's own rule: `Django_Foo.bar` is `django-foo-bar`.
pub fn normal(name: &str) -> String {
    let mut out = String::new();
    for c in name.to_ascii_lowercase().chars() {
        if "-_.".contains(c) {
            if !out.ends_with('-') {
                out.push('-');
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn same_name(registry: Registry, a: &str, b: &str) -> bool {
    match registry {
        Registry::Pypi => normal(a) == normal(b),
        Registry::Nuget => a.eq_ignore_ascii_case(b),
        _ => a == b,
    }
}

/// Another source the project's own files point its manager at.
pub fn other_sources(root: &Path, registry: Registry) -> Option<String> {
    match registry {
        Registry::Npm => [".npmrc", ".yarnrc", ".yarnrc.yml", "bunfig.toml"]
            .iter()
            .find(|f| {
                read(root, f).lines().any(|l| {
                    let l = l.trim();
                    !l.starts_with(['#', ';'])
                        && l.to_ascii_lowercase().contains("registry")
                        && l.contains("//")
                        && !l.contains("registry.npmjs.org")
                        && !l.contains("registry.yarnpkg.com")
                })
            })
            .map(|f| f.to_string()),
        Registry::Packagist => {
            serde_json::from_str::<serde_json::Value>(&read(root, "composer.json"))
                .ok()
                .filter(|c| c.get("repositories").is_some())
                .map(|_| "composer.json".into())
        }
        Registry::Pypi => ["pyproject.toml", "requirements.txt", "Pipfile"]
            .iter()
            .find(|f| {
                let text = read(root, f);
                [
                    "[[tool.uv.index]]",
                    "[[tool.poetry.source]]",
                    "--index-url",
                    "--extra-index-url",
                ]
                .iter()
                .any(|s| text.contains(s))
            })
            .map(|f| f.to_string()),
        Registry::Nuget => ["nuget.config", "NuGet.Config", "NuGet.config"]
            .iter()
            .find(|f| has(root, f))
            .map(|f| f.to_string()),
        Registry::Rubygems => {
            let sources = read(root, "Gemfile")
                .lines()
                .filter(|l| l.trim().starts_with("source "))
                .any(|l| !l.contains("rubygems.org"));
            sources.then(|| "Gemfile".into())
        }
        Registry::Crates | Registry::Go => None,
    }
}

fn command(argv: &[&str], rest: impl IntoIterator<Item = String>) -> Command {
    Command {
        argv: argv.iter().map(|s| s.to_string()).chain(rest).collect(),
        env: Vec::new(),
    }
}

/// The project's virtual environment, where pip installs.
fn venv_python(root: &Path) -> Option<String> {
    let inside = if cfg!(windows) {
        ["Scripts", "python.exe"]
    } else {
        ["bin", "python"]
    };
    [".venv", "venv", "env"].iter().find_map(|dir| {
        let path = root.join(dir).join(inside[0]).join(inside[1]);
        path.is_file().then(|| path.display().to_string())
    })
}

pub fn steps(
    root: &Path,
    registry: Registry,
    packages: &[Exact],
    dev: bool,
    run_scripts: bool,
) -> Result<Steps, String> {
    for p in packages {
        if !valid_name(registry, &p.name) || !valid_version(&p.version) {
            return Err(format!(
                "`{} {}` isn't a package and a version",
                p.name, p.version
            ));
        }
    }
    if !registries(root).contains(&registry) {
        return Err(format!(
            "the project has no file for {} packages",
            registry.label()
        ));
    }
    let specs = |f: &dyn Fn(&Exact) -> String| -> Vec<String> { packages.iter().map(f).collect() };
    let flag = |on: bool, name: &str| on.then(|| name.to_string());
    let mut out = Steps::default();
    match registry {
        Registry::Npm => {
            let manager = local::read(root).manager.unwrap_or(RuntimeKind::Npm);
            let berry = manager == RuntimeKind::Yarn && yarn_berry(root);
            let (base, dev_flag, lock): (&[&str], _, _) = match manager {
                RuntimeKind::Pnpm => (&["pnpm", "add"], "-D", "pnpm-lock.yaml"),
                RuntimeKind::Yarn => (&["yarn", "add"], "--dev", "yarn.lock"),
                RuntimeKind::Bun => (&["bun", "add"], "--dev", "bun.lock"),
                _ => (&["npm", "install"], "--save-dev", "package-lock.json"),
            };
            let names = specs(&|p| format!("{}@{}{}", p.name, caret(p), p.version));
            let quiet = flag(!run_scripts && !berry, "--ignore-scripts");
            let mut add = command(
                base,
                flag(dev, dev_flag).into_iter().chain(names).chain(quiet),
            );
            if berry && !run_scripts {
                add.env.push(("YARN_ENABLE_SCRIPTS".into(), "0".into()));
            }
            out.commands.push(add);
            out.files = vec!["package.json".into(), lock.into()];
        }
        Registry::Packagist => {
            let names = specs(&|p| {
                format!(
                    "{}:{}{}",
                    p.name,
                    caret(p),
                    p.version.trim_start_matches('v')
                )
            });
            let tail = [
                Some("--with-all-dependencies".to_string()),
                Some("--no-interaction".to_string()),
                flag(!run_scripts, "--no-scripts"),
            ];
            out.commands.push(command(
                &["composer", "require"],
                flag(dev, "--dev")
                    .into_iter()
                    .chain(names)
                    .chain(tail.into_iter().flatten()),
            ));
            out.files = vec!["composer.json".into(), "composer.lock".into()];
        }
        Registry::Pypi => python(root, packages, dev, run_scripts, &mut out)?,
        Registry::Rubygems => {
            for p in packages {
                let mut args = vec![
                    p.name.clone(),
                    "--version".into(),
                    match p.pinned {
                        true => p.version.clone(),
                        // Up to the next major, like the other managers.
                        false => {
                            let two: Vec<&str> = p.version.splitn(3, '.').take(2).collect();
                            format!("~> {}", two.join("."))
                        }
                    },
                ];
                if dev {
                    args.extend(["--group".to_string(), "development".to_string()]);
                }
                out.commands.push(command(&["bundle", "add"], args));
            }
            out.files = vec!["Gemfile".into(), "Gemfile.lock".into()];
            if !run_scripts {
                out.warnings.push(
                    "Bundler always compiles a gem's native code; it can't be turned off.".into(),
                );
            }
        }
        Registry::Crates => {
            let names = specs(&|p| {
                let pin = if p.pinned { "=" } else { "" };
                format!("{}@{pin}{}", p.name, p.version)
            });
            out.commands.push(command(
                &["cargo", "add"],
                flag(dev, "--dev").into_iter().chain(names),
            ));
            out.files = vec!["Cargo.toml".into(), "Cargo.lock".into()];
        }
        Registry::Nuget => {
            if dotnet_project(root).len() > 1 {
                return Err("the folder has more than one .NET project; add the package from the one that uses it".into());
            }
            for p in packages {
                let args = [p.name.clone(), "--version".into(), p.version.clone()];
                out.commands
                    .push(command(&["dotnet", "add", "package"], args));
            }
            out.files = dotnet_project(root);
        }
        Registry::Go => {
            let names = specs(&|p| format!("{}@{}", p.name, p.version));
            out.commands.push(command(&["go", "get"], names));
            out.files = vec!["go.mod".into(), "go.sum".into()];
        }
    }
    Ok(out)
}

fn caret(p: &Exact) -> &'static str {
    if p.pinned { "" } else { "^" }
}

fn python(
    root: &Path,
    packages: &[Exact],
    dev: bool,
    run_scripts: bool,
    out: &mut Steps,
) -> Result<(), String> {
    let pyproject = read(root, "pyproject.toml");
    let at_least: Vec<String> = packages
        .iter()
        .map(|p| {
            let range = if p.pinned { "==" } else { ">=" };
            format!("{}{range}{}", p.name, p.version)
        })
        .collect();
    let dev_flag = |name: &str| dev.then(|| name.to_string());
    if has(root, "poetry.lock") || pyproject.contains("[tool.poetry") {
        let names = packages.iter().map(|p| match p.pinned {
            true => format!("{}=={}", p.name, p.version),
            false => format!("{}@^{}", p.name, p.version),
        });
        let mut add = command(
            &["poetry", "add", "--no-interaction"],
            dev_flag("--group=dev").into_iter().chain(names),
        );
        if !run_scripts {
            let only = ("POETRY_INSTALLER_ONLY_BINARY".into(), ":all:".into());
            add.env.push(only);
        }
        out.commands.push(add);
        out.files = vec!["pyproject.toml".into(), "poetry.lock".into()];
    } else if has(root, "Pipfile") {
        let names = packages
            .iter()
            .map(|p| format!("{}=={}", p.name, p.version));
        out.commands.push(command(
            &["pipenv", "install"],
            dev_flag("--dev").into_iter().chain(names),
        ));
        out.files = vec!["Pipfile".into(), "Pipfile.lock".into()];
    } else if has(root, "uv.lock") || pyproject.contains("[project]") {
        out.commands.push(command(
            &["uv", "add"],
            dev_flag("--dev").into_iter().chain(at_least).chain(
                (!run_scripts)
                    .then(|| {
                        packages
                            .iter()
                            .flat_map(|p| ["--no-build-package".to_string(), p.name.clone()])
                    })
                    .into_iter()
                    .flatten(),
            ),
        ));
        out.files = vec!["pyproject.toml".into(), "uv.lock".into()];
    } else {
        let python = venv_python(root).ok_or(
            "the project has no virtual environment; create one first: python -m venv .venv",
        )?;
        let exact: Vec<String> = packages
            .iter()
            .map(|p| format!("{}=={}", p.name, p.version))
            .collect();
        let binary = (!run_scripts).then(|| "--only-binary=:all:".to_string());
        out.commands.push(command(
            &[&python, "-m", "pip", "install"],
            binary.into_iter().chain(exact.clone()),
        ));
        out.files = vec!["requirements.txt".into()];
        out.requirements = exact;
    }
    Ok(())
}

/// Adds the lines pip leaves to you, in place of an older pin of the same package.
pub fn write_requirements(root: &Path, lines: &[String]) -> std::io::Result<()> {
    if lines.is_empty() {
        return Ok(());
    }
    let path = root.join("requirements.txt");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let name = |line: &str| {
        let end = line
            .find(|c: char| !c.is_ascii_alphanumeric() && !"-_.".contains(c))
            .unwrap_or(line.len());
        normal(&line[..end])
    };
    let mut kept: Vec<String> = text
        .lines()
        .filter(|l| {
            let found = name(l.trim());
            found.is_empty() || !lines.iter().any(|new| name(new) == found)
        })
        .map(Into::into)
        .collect();
    kept.extend(lines.iter().cloned());
    std::fs::write(&path, kept.join(eol) + eol)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exact(name: &str, version: &str) -> Vec<Exact> {
        vec![Exact {
            name: name.into(),
            version: version.into(),
            pinned: false,
        }]
    }

    #[test]
    fn a_chosen_version_is_the_one_installed() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for (file, text) in [
            ("package.json", "{}"),
            ("composer.json", "{}"),
            ("Cargo.toml", ""),
            ("Gemfile", ""),
            ("pyproject.toml", "[project]"),
        ] {
            std::fs::write(root.join(file), text).unwrap();
        }
        for (registry, name, expected) in [
            (Registry::Npm, "zod", "npm install zod@1.2.3 "),
            (Registry::Packagist, "a/b", "composer require a/b:1.2.3 "),
            (Registry::Crates, "serde", "cargo add serde@=1.2.3"),
            (
                Registry::Rubygems,
                "rack",
                "bundle add rack --version 1.2.3",
            ),
            (Registry::Pypi, "flask", "uv add flask==1.2.3 "),
        ] {
            let chosen = [Exact {
                pinned: true,
                ..exact(name, "1.2.3").remove(0)
            }];
            let steps = steps(root, registry, &chosen, false, false).unwrap();
            let line = steps.commands[0].argv.join(" ") + " ";
            assert!(line.starts_with(expected), "{line}");
        }
    }

    fn argv(root: &Path, registry: Registry, name: &str, dev: bool) -> String {
        let steps = steps(root, registry, &exact(name, "1.2.3"), dev, false).unwrap();
        steps.commands[0].argv.join(" ")
    }

    #[test]
    fn only_registry_names_pass() {
        for (registry, name) in [
            (Registry::Npm, "@aws-sdk/client-s3"),
            (Registry::Npm, "express"),
            (Registry::Packagist, "league/flysystem"),
            (Registry::Go, "github.com/aws/aws-sdk-go-v2/service/s3"),
            (Registry::Nuget, "AWSSDK.S3"),
        ] {
            assert!(valid_name(registry, name), "{name}");
        }
        for (registry, name) in [
            (Registry::Npm, "--registry=http://evil"),
            (Registry::Npm, "git+https://github.com/a/b"),
            (Registry::Npm, "a/b"),
            (Registry::Npm, "../folder"),
            (Registry::Npm, "@a/b/c"),
            (Registry::Pypi, "boto3 --index-url=x"),
            (Registry::Pypi, "-r"),
            (Registry::Packagist, "flysystem"),
            (Registry::Go, "fmt"),
            (Registry::Go, "github.com/../x"),
            (Registry::Crates, ""),
        ] {
            assert!(!valid_name(registry, name), "{name}");
        }
        assert!(!valid_version("1.0 --x"));
        assert!(!valid_version("-1"));
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("package.json"), "{}").unwrap();
        assert!(steps(dir.path(), Registry::Npm, &exact("a;rm", "1"), false, false).is_err());
    }

    #[test]
    fn each_manager_gets_its_own_command() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let write = |file: &str, text: &str| std::fs::write(root.join(file), text).unwrap();
        assert!(registries(root).is_empty());
        assert!(steps(root, Registry::Npm, &exact("a", "1"), false, false).is_err());

        write("package.json", "{}");
        assert_eq!(
            argv(root, Registry::Npm, "zod", true),
            "npm install --save-dev zod@^1.2.3 --ignore-scripts"
        );
        write("pnpm-lock.yaml", "lockfileVersion: '9.0'\n");
        assert_eq!(
            argv(root, Registry::Npm, "zod", false),
            "pnpm add zod@^1.2.3 --ignore-scripts"
        );
        write("composer.json", "{}");
        assert_eq!(
            argv(root, Registry::Packagist, "a/b", false),
            "composer require a/b:^1.2.3 --with-all-dependencies --no-interaction --no-scripts"
        );
        assert_eq!(registries(root), [Registry::Packagist, Registry::Npm]);

        write("requirements.txt", "Django==5.0\nBoto3==1.0\n");
        let error = steps(root, Registry::Pypi, &exact("boto3", "2"), false, false).unwrap_err();
        assert!(error.contains(".venv"), "{error}");
        write_requirements(root, &["boto3==2".into()]).unwrap();
        assert_eq!(read(root, "requirements.txt"), "Django==5.0\nboto3==2\n");
        assert_eq!(declared(root, Registry::Pypi), ["django", "boto3"]);
        write("pyproject.toml", "[project]\nname = \"x\"\n");
        assert_eq!(
            argv(root, Registry::Pypi, "boto3", false),
            "uv add boto3>=1.2.3 --no-build-package boto3"
        );
        write("poetry.lock", "");
        assert!(argv(root, Registry::Pypi, "boto3", true).starts_with("poetry add"));
        write("go.mod", "module x\n");
        assert_eq!(
            argv(root, Registry::Go, "github.com/a/b", false),
            "go get github.com/a/b@1.2.3"
        );
    }

    #[test]
    fn another_source_is_noticed() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert_eq!(other_sources(root, Registry::Npm), None);
        std::fs::write(
            root.join(".npmrc"),
            "registry=https://registry.npmjs.org/\n",
        )
        .unwrap();
        assert_eq!(other_sources(root, Registry::Npm), None);
        std::fs::write(
            root.join(".npmrc"),
            "@acme:registry=https://npm.acme.dev/\n",
        )
        .unwrap();
        assert_eq!(
            other_sources(root, Registry::Npm).as_deref(),
            Some(".npmrc")
        );
    }
}
