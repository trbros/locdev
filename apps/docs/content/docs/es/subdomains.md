# Subdominios y comodines

Cada sitio responde en su propio dominio (`tienda.test`) y, por defecto, en **cualquier subdominio**: `admin.tienda.test`, `api.tienda.test`, `cliente1.tienda.test`. Ese es el comodín `*.tienda.test`. El proxy pasa el encabezado `Host` intacto (más `X-Forwarded-Host`), así que una aplicación multi-tenant descubre el tenant por el nombre.

## Reglas

Una regla envía un subdominio a otro lugar:

| Destino             | Ejemplo                | Uso                                                                |
| ------------------- | ---------------------- | ------------------------------------------------------------------ |
| otro puerto         | `api → 127.0.0.1:9000` | una API que corre fuera de LocDev                                  |
| un proceso auxiliar | `ws → reverb`          | el servidor WebSocket del sitio, en el puerto que le asignó LocDev |
| el propio sitio     | `admin → site`         | con el comodín desactivado, permitir solo algunos subdominios      |

El patrón es la parte anterior al dominio del sitio: `api`, `admin.eu` o un comodín al inicio, como `*.tenants`, que vale para **uno o más niveles** (`acme.tenants`, `a.b.tenants`).

Cuando varias reglas coinciden, gana la más específica: la exacta vence al comodín y, entre comodines, gana el sufijo más largo. Con `*.tenants`, `vip.tenants` y `*.eu.tenants`, el nombre `vip.tenants.tienda.test` va a `vip.tenants`, y `acme.eu.tenants.tienda.test` va a `*.eu.tenants`.

```bash
locdev subdomain add api tienda --port 9000
locdev subdomain add '*.tenants' tienda
locdev subdomain add ws tienda --process reverb
locdev subdomain list tienda
locdev subdomain remove api tienda
```

En la aplicación, la sección está en **Site → Settings → subdomains**.

## Desactivar el comodín

```bash
locdev subdomain wildcard off tienda
```

Con el comodín desactivado, solo responden el dominio del sitio y los subdominios con regla. Los demás reciben una página 404 que explica el motivo.

## HTTPS

El certificado de cada nombre lo emite al momento la CA local, a partir del nombre pedido en la conexión (SNI). Cubre `tienda.test`, `*.tienda.test` y, para nombres más profundos, el comodín del nivel correcto: `cliente1.tenants.tienda.test` recibe un certificado con `*.tenants.tienda.test`. Un comodín solo cubre un nivel, por eso `*.tienda.test` solo no bastaría. La CA solo emite para `.test` y `.localhost` (restricción de nombres), y confiar en ella sigue requiriendo tu consentimiento (`locdev tls trust`).

Los WebSockets pasan por el proxy en todos los subdominios, por HTTP y HTTPS.

## Frameworks que solo enrutan por ruta

Laravel, Symfony, Rails, WordPress, ASP.NET Core y Go eligen la ruta por el nombre de la dirección. Next.js, Nuxt, SvelteKit, Astro, Express, Django y muchos otros solo miran la ruta: `admin.shop.test/users` y `shop.test/users` abren la misma página.

![Los archivos que hacen que la aplicación responda a sus subdominios, antes de escribirlos](screenshot:subdomain-files)

Para esos, LocDev añade un pequeño **transporte** al proyecto. Dices qué ruta corresponde a cada subdominio, y la app responde con las rutas que ya tiene:

| Dirección               | Regla                     | Ruta en la app         |
| ----------------------- | ------------------------- | ---------------------- |
| `admin.shop.test/users` | `admin → /admin`          | `/admin/users`         |
| `acme.shop.test/orders` | `* → /tenants/:subdomain` | `/tenants/acme/orders` |
| `shop.test/users`       | ninguna                   | `/users`               |

```bash
locdev subdomain setup shop --route admin=/admin --route '*=/tenants/:subdomain' --domain shop.com
locdev subdomain check shop
```

`setup` muestra cada archivo antes de escribir y pregunta primero (`--dry-run` solo muestra). En la aplicación está en **Sitio → Configuración → subdominios → Subdominios que responde la app**. El código va a la carpeta `subdomains` del proyecto (`src/subdomains` en SvelteKit), no tiene dependencias y **no necesita LocDev para funcionar**: haz commit, y producción funciona igual. Un middleware o hook que ya tengas nunca se reemplaza; recibes las líneas para añadirle.

| Framework                                                  | Qué hace LocDev                                                                              |
| ---------------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| Next.js                                                    | crea el `proxy` (`middleware` hasta la 15)                                                   |
| Nuxt 3 y 4                                                 | crea un plugin del servidor y las opciones del router                                        |
| SvelteKit                                                  | crea el hook `reroute`                                                                       |
| Astro                                                      | crea el middleware; las páginas deben renderizarse bajo demanda                              |
| Express, Fastify, NestJS, Hono y otros servidores Node.js  | añade un import al archivo que arranca el servidor                                           |
| Hono, Elysia y otros en Bun, Deno o Workers                | añade el código y muestra cómo envolver `fetch`                                              |
| Django, Flask, FastAPI                                     | añade el middleware a `wsgi.py`/`asgi.py` o justo después de crear la app                    |
| PHP con front controller                                   | añade una línea a `index.php`                                                                |
| Vue con Vue Router                                         | envuelve el history del router                                                               |
| React, Angular y otras apps de navegador                   | añade las reglas y una función que dice el subdominio; elegir las rutas es cosa de tu código |
| React Router (modo framework), SolidStart, Qwik, RedwoodJS | nada: la parte del navegador no coincidiría con el servidor                                  |
| Sitios estáticos (Hugo, Gatsby, HTML)                      | nada: lo hace el hosting, con rewrites por dominio                                           |

Conviene saber:

- `www` es el sitio principal, salvo que una regla lo nombre. Los archivos como `.css` y `.png`, y los del propio framework (`/_next`…), se quedan como están; `--ignore /webhooks` añade una ruta a esa lista.
- La app recibe el subdominio en la cabecera `x-subdomain`; una enviada por el visitante se descarta. En SvelteKit y Astro, léelo de la dirección.
- Los enlaces a `/users` y a `/admin/users` funcionan en `admin.shop.test`. En Nuxt y Vue, enlaza a la ruta de la propia app (`/admin/users`); la barra de direcciones muestra la corta.
- **No es control de acceso:** `/admin` sigue respondiendo en el dominio principal. Comprueba los permisos en la app, y que los datos de un tenant solo los lean sus miembros.
- Una cookie creada por `admin.shop.com` no se envía a `shop.com`. Para compartir la sesión, crea la cookie con `Domain=shop.com`.
- Una regla de LocDev que envía el mismo subdominio a un puerto o proceso va primero en este equipo.

### En producción

El transporte solo responde a lo que llega a la app. El dominio también necesita:

1. **El dominio de producción en las reglas** (`--domain shop.com`). Sin él, solo responde el sitio principal. Las direcciones de vista previa (`…vercel.app`) siempre abren el sitio principal.
2. **Un registro DNS comodín**, `*.shop.com`, o un registro por subdominio.
3. **Un certificado para el comodín.** Let's Encrypt solo lo emite con el desafío de DNS.

| Hosting            | Para `*.shop.com`                                                                       |
| ------------------ | --------------------------------------------------------------------------------------- |
| Vercel             | añade el dominio comodín y usa los nameservers de Vercel, o delégales `_acme-challenge` |
| Netlify            | con Netlify DNS el certificado ya cubre los subdominios; si no, sube tu propio comodín  |
| Render, Railway    | añade el dominio comodín y crea los CNAME que muestran, incluido `_acme-challenge`      |
| Fly.io             | `fly certs add "*.shop.com"` y los registros que pida                                   |
| Tu propio servidor | reenvía la cabecera `Host` (`proxy_set_header Host $host;` en nginx)                    |

Después, por framework: Django necesita `.shop.com` en `ALLOWED_HOSTS`; SvelteKit con adapter-node necesita `ORIGIN` sin definir, y una página con `prerender = true` la pide el servidor a su propia dirección pública. La pestaña **Deploy** y `locdev deploy analyze` comprueban que el transporte esté conectado y tenga su dominio de producción.

Probado en desarrollo y en builds de producción, en Linux, con Next.js 15 y 16, Nuxt 4, SvelteKit 2 y 3 y Astro 7; y ejecutando Express, Fastify, Koa, NestJS, Hono, Django 6, Flask, FastAPI y PHP 8.3. Nuxt 3, Vue sin Nuxt, Deno, Workers y los hostings de arriba no los hemos probado.

Fuentes, revisadas el 27/12/2026: [Vercel](https://vercel.com/docs/domains/managing-dns-records), [Netlify](https://docs.netlify.com/manage/domains/secure-domains-with-https/https-ssl/), [Render](https://render.com/docs/custom-domains), [Railway](https://docs.railway.com/networking/domains/working-with-domains), [Fly.io](https://fly.io/docs/networking/custom-domain/) y [Let's Encrypt](https://letsencrypt.org/docs/faq/).

## Probar un nombre

```bash
locdev route api.tienda.test
```

```text
api.tienda.test
  ok   dns    127.0.0.1 through LocDev's DNS server
  ok   route  tienda: port 9000 (rule api)
  ok   https  served on :443, certificate for tienda.test, *.tienda.test, …
```

Cada línea es un paso separado:

- **dns:** ¿el nombre llega a esta máquina? ¿Y respondió el DNS de LocDev?
- **route:** a dónde envía el proxy el nombre, y si algo responde en ese puerto ahora.
- **https:** qué nombres cubre el certificado, y si la CA es confiable.

El comando termina con error cuando falla el DNS o la ruta. En la aplicación, la misma prueba está al final de la sección de subdominios.
