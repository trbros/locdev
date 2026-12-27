# Troubleshooting

Always start with:

```bash
locdev doctor
```

![Doctor](screenshot:doctor)

## Fix what LocDev can fix

```bash
locdev doctor --fix
```

It starts the daemon if it's stopped, goes through the checks that a LocDev command solves (the `.test` domain, HTTPS, a missing runtime, [sites from another tool](/docs/parked-folders#coming-from-laragon-herd-valet-or-xampp)) and asks before each change. Refusing one moves on to the next, and the checks run again at the end. What needs you, such as a port to free, stays in the list with its instructions.

The first `locdev start` on a computer runs the same checks by itself and shows only what is left to set up. In the app, those steps are on the [Dashboard](/docs/app#first-steps), and **Tools → Doctor** has a button next to each check it can solve.

## What is checked

| Check                         | What it means                                                                                                                                                                      |
| ----------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Daemon                        | Whether the CLI can talk to `locdevd`, and whether the protocol versions match.                                                                                                    |
| LocDev folders                | Whether LocDev can write to its config, data, log and runtime folders.                                                                                                             |
| Project permissions           | Whether LocDev is allowed to read each project folder.                                                                                                                             |
| Project folders               | Whether the registered folders still exist.                                                                                                                                        |
| HTTP proxy / HTTPS proxy      | Whether the proxy is listening and whether it had to fall back to the fallback port (and why).                                                                                     |
| HTTP port 80 / HTTPS port 443 | Whether the ports are free, used by LocDev itself or by another program, and which one.                                                                                            |
| Local CA                      | Whether the system trusts the local CA.                                                                                                                                            |
| Browser certificate stores    | Whether Chrome/Firefox (Linux) trust the CA.                                                                                                                                       |
| DNS server                    | Whether the `*.test` server is up.                                                                                                                                                 |
| .test resolver                | Where `*.test` really goes: LocDev, another tool or nowhere.                                                                                                                       |
| PHP, Composer, Node.js, npm   | Whether LocDev or the system has them, and whether a registered site needs one that is missing.                                                                                    |
| Each site's runtimes          | A pinned version that isn't installed, a version outside the range the project declares, a version the publisher no longer supports, a package manager that needs a newer runtime. |
| Each runtime's default        | Whether the default set in `runtimes.toml` is still installed.                                                                                                                     |
| Secrets vault                 | Whether the key of the secret variables vault is reachable (keyring or file).                                                                                                      |
| Framework definitions         | The definitions revision in use, its source (built-in or downloaded with a verified signature) and the last check.                                                                 |
| Sites from Laragon, Herd…     | Folders of Laragon, Herd, Valet, XAMPP, WampServer or MAMP that LocDev doesn't serve yet.                                                                                          |

## Common problems

### `the daemon is not running`

```bash
locdev start
```

If it doesn't start, see the daemon log, `logs/locdevd.log` in the data folder (on Linux, `~/.local/share/locdev/logs/locdevd.log`; the folder table is in [Configuration](/docs/configuration)).

### Port 80/443 in use

Another tool (Apache, nginx, Valet, Herd, Yerd…) holds the port. LocDev switches to 7080/7443 and shows it in the status bar. `doctor` names the program when the system allows it; when it belongs to another user, it shows the command that finds it. Stop that program (or turn off its automatic start) and run `locdev restart`, or change `proxy.http_port` / `tls.https_port`.

### LocDev can't write to its folders

Usually a LocDev command ran once with `sudo`, and the files it created belong to the administrator. `doctor` lists the folders and the command that gives them back to you. LocDev never needs `sudo`: it asks for administrator rights by itself in the few steps that use them.

### `*.test → another tool`

Another tool configured the resolver for `.test`. `doctor` shows its file. Remove it if you no longer use that tool and run `locdev dns install`.

### The browser still warns about the certificate

1. Check that `locdev tls status` shows `system trusted` and `browsers trusted`.
2. Restart the browser completely.
3. On Linux, install `libnss3-tools` and run `locdev tls trust` again.

### A Vite project answers "Blocked request"

In the processes LocDev starts, the site's names are already allowed (see [Dev servers](/docs/servers)). If you run Vite outside LocDev, add `server: { allowedHosts: [".test"] }` to `vite.config`, or use the `.localhost` URL.

### The site fails to start

Open the site in the app or run `locdev logs <name>`. The process output shows the error, for example a missing PHP extension or a dependency that isn't installed.
