# .test domains (DNS)

## How it works

The daemon runs a minimal DNS server on `127.0.0.1:10053`, on loopback only. It answers `*.test → 127.0.0.1` at any depth (`blog.test`, `api.blog.test`, `client1.tenants.blog.test`) and refuses every other zone. To make the operating system ask it **only** for `.test`, LocDev uses each OS's native mechanism:

| OS                       | Mechanism              | Where                                           |
| ------------------------ | ---------------------- | ----------------------------------------------- |
| Linux (systemd-resolved) | routing domain `~test` | `/etc/systemd/resolved.conf.d/locdev-test.conf` |
| macOS                    | per-domain resolver    | `/etc/resolver/test`                            |
| Windows                  | NRPT rule              | rule with the comment `Managed by LocDev`       |

A `hosts` file won't do, because it has no wildcard: every new site and subdomain would need another edit as administrator. LocDev never edits it.

DNS and routing are two different things. DNS brings the name to this machine; the proxy decides which site and port each name goes to ([Subdomains](/docs/subdomains)). `locdev route <host>` shows both steps and a name's certificate.

## Turning it on

```bash
locdev dns install
```

The command shows the exact script and runs it only after you confirm, through `sudo`. In the app, the same lives in **Settings → dns**, using the system's authorization prompt.

![Settings → dns: server, system resolver and conflicts with other tools.](screenshot:settings-dns)

![Nothing runs before you see the script and authorize it.](screenshot:authorize-dns)

To undo:

```bash
locdev dns uninstall
```

Uninstall only removes what carries the `Managed by LocDev` mark.

## With nothing set up: `.localhost`

While `*.test` doesn't resolve, site URLs use `.localhost`, which Chrome, Firefox, Safari and Edge resolve to the local machine on their own. The proxy serves both suffixes: `blog.test` and `blog.localhost` reach the same site.

## Something already running on a port

A Docker container, a server you started in a terminal, any program with a web page on a port: LocDev can put a `.test` address with HTTPS in front of it, and you keep starting it the way you always did.

**The port number is already an address.** With `*.test` set up, `https://8001.test` opens what runs on port 8001. There is nothing to add.

**A name is easier to remember.** In **Tools → Local ports**, or in the terminal:

```bash
locdev forward                  # what is open on this computer
locdev forward 8001 shop        # https://shop.test → port 8001
locdev forward 8001             # the name comes from the container or the folder
locdev forward remove shop      # the program keeps running
```

![Local ports: your addresses and what is open on this computer.](screenshot:ports)

- LocDev never starts, stops or changes the program. The address stays when it stops, and works again when it comes back.
- Containers show up with the name Docker gives them. In Compose, the port has to be published (`ports: ["8001:80"]`).
- WebSockets and every subdomain (`api.shop.test`) go to the same port.
- Vite's and webpack's dev servers refuse names they don't know. When that happens, LocDev asks again as `shop.localhost`, which they accept.
- The port has to speak plain HTTP. A server that only answers HTTPS doesn't work.
- Port numbers below 1024, and the ones browsers block (6000, for example), only work with a name.

> [!TIP]
> Some applications keep their own address in their settings and use it in links, such as WordPress (`WP_HOME`) and Laravel (`APP_URL`). Change it to `https://shop.test`. If the application still builds `http://` links, make it trust the proxy (`X-Forwarded-Proto`).

To turn the port numbers off, set `port_names = false` in `config.toml`'s [`[proxy]`](/docs/configuration).

### LocDev asks when a server appears

When a container or a server in one of your project folders starts answering, LocDev opens with a question: give it an address? The name is already filled in; you can change it, leave it for later or never be asked about that server again.

![The question about two servers that appeared.](screenshot:server-offer)

It asks once per server, while the app is open (in the tray counts). To tell a web server from anything else, it sends the port a `HEAD /` request until it answers. Databases, other apps and the temporary ports of test runs don't count. Turn it off in **Tools → Local ports** or with `locdev forward ask off`; `on` also asks again about the ones you had refused.

## Conflicts with other tools

If another tool also claims `.test` (for example a `yerd-test.conf` or `valet.conf` in systemd-resolved), LocDev shows the file as a conflict, **but never edits it**. With two servers for the same domain, lookups can get slow or land on the wrong tool; remove the other tool's file if you no longer use it.

## Proving it works

`doctor` resolves a random name (`locdev-probe-<n>.test`) through the system and checks that it reached LocDev's server. That way it tells three situations apart:

- `*.test → LocDev`: all good;
- `*.test → another tool`: it resolves, but through another tool;
- `not resolving`: not set up yet.

> [!NOTE]
> Vite blocks unknown hosts by default. In the processes LocDev starts, it allows the site's names (`blog.test` and `.blog.test`) through the `__VITE_ADDITIONAL_SERVER_ALLOWED_HOSTS` variable, without touching `vite.config`. If you run Vite outside LocDev, give its port an [address](#something-already-running-on-a-port) or add `server: { allowedHosts: [".test"] }`. `.localhost` is always allowed.

## Windows

On Windows the strategy is NRPT (Name Resolution Policy Table), the system's own per-domain routing:

- **One rule for `.test` covers every subdomain**, at any depth. That's what the `hosts` file can't do, and the reason other tools struggle with wildcards on Windows.
- **Only `.test` is affected:** the rest of the machine's DNS stays as it was, and no network adapter is changed.
- **The rule takes no port**, so LocDev's DNS server listens on port 53, which on Windows doesn't need administrator rights. It tries `127.0.0.1:53` and, if another program already holds that address (another local DNS server, for example), moves to its own loopback address, `127.53.0.1:53`. The rule points to the address that actually bound.
- If the two later drift apart, `doctor` warns and `locdev dns install` rewrites the rule. Other tools' NRPT rules for `.test` show up as conflicts and are never changed.
- **Chrome and Edge** detect NRPT rules and, because of them, stop using their own resolver and go through Windows'. This is in the Chromium source (`net/dns/public/win_dns_system_settings.cc` and `dns_config_service_win.cc`). If the browser has "Secure DNS" pointed at a fixed provider, or Firefox uses DNS over HTTPS, add `test` to the exceptions (in Firefox, `network.trr.excluded-domains`).
- **Installing the rule needs administrator rights.** The app and the CLI show the PowerShell script (`Add-DnsClientNrptRule`) before running it, and Windows asks for authorization (UAC).

> [!WARNING]
> The Windows behavior was checked in the code and in tests on Linux (the address fallback runs the same). It hasn't been tested on a real Windows machine yet.
