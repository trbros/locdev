// @locdev/subdomains 0.1.0, https://locdev.app/docs/subdomains
import { publicPath, resolve } from "./core.mjs";

/**
 * A Vue Router history that shows `/users` and routes `/admin/users` on the
 * `admin` subdomain: `createRouter({ history: subdomains(createWebHistory(), config) })`.
 */
export function subdomains(history, config, host = globalThis.location?.host) {
  const enter = (path) => resolve(host, path, config).path;
  const leave = (path) => publicPath(host, path, config);
  return {
    get base() {
      return history.base;
    },
    get location() {
      return enter(history.location);
    },
    get state() {
      return history.state;
    },
    push: (to, data) => history.push(leave(to), data),
    replace: (to, data) => history.replace(leave(to), data),
    go: (delta, trigger) => history.go(delta, trigger),
    listen: (callback) => history.listen((to, from, info) => callback(enter(to), enter(from), info)),
    createHref: (path) => history.createHref(leave(path)),
    destroy: () => history.destroy(),
  };
}
