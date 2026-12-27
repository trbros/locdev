// @locdev/subdomains 0.1.0, https://locdev.app/docs/subdomains
import { resolve } from "./core.mjs";

/** Astro middleware (4.13+). Only pages rendered on demand have a request to read. */
export function subdomains(config) {
  return (context, next) => {
    if (context.isPrerendered) return next();
    const { pathname, search } = context.url;
    const { path } = resolve(context.request.headers.get("host"), pathname, config);
    return path === pathname ? next() : next(path + search);
  };
}
