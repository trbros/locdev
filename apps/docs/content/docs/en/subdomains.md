# Subdomains and wildcards

Every site answers on its own domain (`shop.test`) and, by default, on **any subdomain**: `admin.shop.test`, `api.shop.test`, `client1.shop.test`. That's the `*.shop.test` wildcard. The proxy passes the `Host` header through untouched (plus `X-Forwarded-Host`), so a multi-tenant app finds the tenant by name.

## Rules

A rule sends a subdomain somewhere else:

| Destination          | Example                | Use                                                     |
| -------------------- | ---------------------- | ------------------------------------------------------- |
| another port         | `api → 127.0.0.1:9000` | an API that runs outside LocDev                         |
| an auxiliary process | `ws → reverb`          | the site's WebSocket server, on the port LocDev gave it |
| the site itself      | `admin → site`         | with the wildcard off, allow only some subdomains       |

The pattern is the part before the site's domain: `api`, `admin.eu` or a leading wildcard such as `*.tenants`, which matches **one or more levels** (`acme.tenants`, `a.b.tenants`).

When several rules match, the most specific wins: an exact rule beats a wildcard, and among wildcards the longest suffix wins. With `*.tenants`, `vip.tenants` and `*.eu.tenants`, the name `vip.tenants.shop.test` goes to `vip.tenants`, and `acme.eu.tenants.shop.test` goes to `*.eu.tenants`.

```bash
locdev subdomain add api shop --port 9000
locdev subdomain add '*.tenants' shop
locdev subdomain add ws shop --process reverb
locdev subdomain list shop
locdev subdomain remove api shop
```

In the app, the section is in **Site → Settings → subdomains**.

## Turning the wildcard off

```bash
locdev subdomain wildcard off shop
```

With the wildcard off, only the site's domain and the subdomains with a rule answer. Others get a 404 page that explains why.

## HTTPS

Each name's certificate is issued on the fly by the local CA, from the name requested in the connection (SNI). It covers `shop.test`, `*.shop.test` and, for deeper names, the wildcard at the right level: `client1.tenants.shop.test` gets a certificate with `*.tenants.shop.test`. A wildcard only covers one level, which is why `*.shop.test` alone wouldn't do. The CA only issues for `.test` and `.localhost` (name constraints), and trusting it still needs your consent (`locdev tls trust`).

WebSockets go through the proxy on every subdomain, over HTTP and HTTPS.

## Frameworks that only route by path

Laravel, Symfony, Rails, WordPress, ASP.NET Core and Go choose a route by the name in the address. Next.js, Nuxt, SvelteKit, Astro, Express, Django and many others only look at the path: `admin.shop.test/users` and `shop.test/users` open the same page.

![The files that make the app answer its subdomains, before they are written](screenshot:subdomain-files)

For those, LocDev adds a small **transport** to the project. You say which path each subdomain is, and the app answers it with the routes it already has:

| Address                 | Rule                      | Route in the app       |
| ----------------------- | ------------------------- | ---------------------- |
| `admin.shop.test/users` | `admin → /admin`          | `/admin/users`         |
| `acme.shop.test/orders` | `* → /tenants/:subdomain` | `/tenants/acme/orders` |
| `shop.test/users`       | none                      | `/users`               |

```bash
locdev subdomain setup shop --route admin=/admin --route '*=/tenants/:subdomain' --domain shop.com
locdev subdomain check shop
```

`setup` shows every file before it writes and asks first (`--dry-run` only shows). In the app, it's in **Site → Settings → subdomains → Subdomains answered by the app**. The code goes into the project's `subdomains` folder (`src/subdomains` in SvelteKit), has no dependencies and **doesn't need LocDev to run**: commit it, and production works the same way. A middleware or hook you already have is never replaced; you get the lines to add to it.

| Framework                                                  | What LocDev does                                                                        |
| ---------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| Next.js                                                    | creates `proxy` (`middleware` up to 15)                                                 |
| Nuxt 3 and 4                                               | creates a server plugin and the router options                                          |
| SvelteKit                                                  | creates the `reroute` hook                                                              |
| Astro                                                      | creates the middleware; the pages must be rendered on demand                            |
| Express, Fastify, NestJS, Hono and other Node.js servers   | adds one import to the file that starts the server                                      |
| Hono, Elysia and others on Bun, Deno or Workers            | adds the code and shows how to wrap `fetch`                                             |
| Django, Flask, FastAPI                                     | adds the middleware to `wsgi.py`/`asgi.py` or right after the app is created            |
| PHP with a front controller                                | adds one line to `index.php`                                                            |
| Vue with Vue Router                                        | wraps the router's history                                                              |
| React, Angular and other browser apps                      | adds the rules and a function that says the subdomain; choosing the routes is your code |
| React Router (framework mode), SolidStart, Qwik, RedwoodJS | nothing: their browser half would disagree with the server                              |
| Static sites (Hugo, Gatsby, HTML)                          | nothing: the host does it, with rewrites by domain                                      |

Good to know:

- `www` is the main site, unless a rule names it. Files such as `.css` and `.png`, and the framework's own (`/_next`…), stay as they are; `--ignore /webhooks` adds a path to that list.
- The app gets the subdomain in the `x-subdomain` header; one sent by the visitor is thrown away. In SvelteKit and Astro, read it from the address.
- Links to `/users` and to `/admin/users` both work on `admin.shop.test`. In Nuxt and Vue, link to the app's own route (`/admin/users`); the address bar shows the short one.
- **It isn't access control:** `/admin` still answers on the main domain. Check permissions in the app, and check that a tenant's data is only read by its members.
- A cookie set by `admin.shop.com` isn't sent to `shop.com`. To share a login, set the cookie with `Domain=shop.com`.
- A LocDev rule that sends the same subdomain to a port or a process comes first on this computer.

### In production

The transport only answers what reaches the app. The domain also needs:

1. **The production domain in the rules** (`--domain shop.com`). Without it only the main site answers. Preview addresses (`…vercel.app`) always open the main site.
2. **A wildcard DNS record**, `*.shop.com`, or one record per subdomain.
3. **A certificate for the wildcard.** Let's Encrypt only issues it with the DNS challenge.

| Host            | For `*.shop.com`                                                                                    |
| --------------- | --------------------------------------------------------------------------------------------------- |
| Vercel          | add the wildcard domain and use Vercel's nameservers, or delegate `_acme-challenge` to them         |
| Netlify         | with Netlify DNS the certificate already covers the subdomains; otherwise, upload your own wildcard |
| Render, Railway | add the wildcard domain and create the CNAMEs they show, `_acme-challenge` included                 |
| Fly.io          | `fly certs add "*.shop.com"` and the records it asks for                                            |
| Your own server | pass the `Host` header on (`proxy_set_header Host $host;` in nginx)                                 |

Then, by framework: Django needs `.shop.com` in `ALLOWED_HOSTS`; SvelteKit with adapter-node needs `ORIGIN` unset, and a page with `prerender = true` is fetched by the server from its own public address. The **Deploy** tab and `locdev deploy analyze` check that the transport is connected and has its production domain.

Tested in development and in production builds, on Linux, with Next.js 15 and 16, Nuxt 4, SvelteKit 2 and 3 and Astro 7; and running Express, Fastify, Koa, NestJS, Hono, Django 6, Flask, FastAPI and PHP 8.3. Nuxt 3, Vue without Nuxt, Deno, Workers and the hosts above weren't tested by us.

Sources, checked on 2026-12-27: [Vercel](https://vercel.com/docs/domains/managing-dns-records), [Netlify](https://docs.netlify.com/manage/domains/secure-domains-with-https/https-ssl/), [Render](https://render.com/docs/custom-domains), [Railway](https://docs.railway.com/networking/domains/working-with-domains), [Fly.io](https://fly.io/docs/networking/custom-domain/) and [Let's Encrypt](https://letsencrypt.org/docs/faq/).

## Testing a name

```bash
locdev route api.shop.test
```

```text
api.shop.test
  ok   dns    127.0.0.1 through LocDev's DNS server
  ok   route  shop: port 9000 (rule api)
  ok   https  served on :443, certificate for shop.test, *.shop.test, …
```

Each line is a separate step:

- **dns:** does the name reach this machine? And was it LocDev's DNS that answered?
- **route:** where the proxy sends the name, and whether something answers on that port right now.
- **https:** which names the certificate covers, and whether the CA is trusted.

The command exits with an error when DNS or the route fails. In the app, the same test is at the end of the subdomains section.
