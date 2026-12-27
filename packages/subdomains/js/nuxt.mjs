// @locdev/subdomains 0.1.0, https://locdev.app/docs/subdomains
import { HEADER, resolve } from "./core.mjs";
import { subdomains as shorten } from "./vue.mjs";

/** The browser's history: `/users` in the address bar, `/admin/users` in the router. */
export function history(inner, config) {
  const short = shorten(inner, config);
  // Nuxt renders links on the server without asking the history: they keep
  // the app's own path there and here, and both addresses work.
  short.createHref = inner.createHref;
  return short;
}

/** A Nitro plugin (`server/plugins/`): pages and API routes get the subdomain's path. */
export function subdomains(config) {
  return ({ h3App }) => {
    const handler = h3App.handler;
    // Before h3: it reads the path once, so a middleware is too late.
    h3App.handler = (event) => {
      const { req } = event.node;
      const { subdomain, path } = resolve(req.headers.host, req.url, config);
      req.url = path;
      event._path = undefined;
      delete req.headers[HEADER];
      if (subdomain) req.headers[HEADER] = subdomain;
      return handler(event);
    };
  };
}
