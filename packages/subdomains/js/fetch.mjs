// @locdev/subdomains 0.1.0, https://locdev.app/docs/subdomains
import { HEADER, resolve } from "./core.mjs";

/**
 * For servers that take a `fetch` handler (Hono or Elysia on Bun, Deno,
 * Cloudflare Workers): `export default { fetch: subdomains(app.fetch, config) }`.
 */
export function subdomains(handler, config) {
  return (request, ...rest) => {
    const url = new URL(request.url);
    const { subdomain, path } = resolve(request.headers.get("host") ?? url.host, url.pathname, config);
    url.pathname = path;
    const next = new Request(url, request);
    next.headers.delete(HEADER);
    if (subdomain) next.headers.set(HEADER, subdomain);
    return handler(next, ...rest);
  };
}
