// @locdev/subdomains 0.1.0, https://locdev.app/docs/subdomains
import { resolve } from "./core.mjs";

/** SvelteKit's `reroute` hook (2.3+): runs on the server and in the browser. */
export function subdomains(config) {
  return ({ url }) => resolve(url.host, url.pathname, config).path;
}
