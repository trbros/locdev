import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

import { publicPath, resolve } from "./core.mjs";
import { subdomains as forFetch } from "./fetch.mjs";
import { subdomains as forVue } from "./vue.mjs";

// The same cases run against every language's package.
const { config, cases } = JSON.parse(readFileSync(new URL("../cases.json", import.meta.url), "utf8"));

test("every host and path resolves as agreed", () => {
  for (const { host, url, subdomain, path } of cases) {
    const got = resolve(host, url, config);
    assert.deepEqual({ subdomain: got.subdomain, path: got.path }, { subdomain, path }, `${host} ${url}`);
    // Resolving what came out changes nothing: some frameworks run twice.
    if (host.startsWith("admin.") && path.startsWith("/")) assert.equal(resolve(host, path, config).path, path);
  }
});

test("trailingSlash keeps the root's slash", () => {
  assert.equal(resolve("admin.shop.com", "/", { ...config, trailingSlash: true }).path, "/admin/");
});

test("the browser's address leaves the prefix out", () => {
  assert.equal(publicPath("admin.shop.test", "/admin/users?x=1", config), "/users?x=1");
  assert.equal(publicPath("admin.shop.test", "/admin", config), "/");
  assert.equal(publicPath("admin.shop.test", "/about", config), "/about");
  assert.equal(publicPath("shop.test", "/admin/users", config), "/admin/users");
  assert.equal(publicPath("acme.shop.test", "/tenants/acme/orders", config), "/orders");
});

test("a fetch handler gets the path and a header the client can't forge", async () => {
  const handler = forFetch(async (r) => `${new URL(r.url).pathname} ${r.headers.get("x-subdomain")} ${await r.text()}`, config);
  const send = (host) =>
    handler(new Request(`https://${host}/users`, { method: "POST", body: "hi", headers: { "x-subdomain": "root" } }));
  assert.equal(await send("admin.shop.com"), "/admin/users admin hi");
  assert.equal(await send("shop.com"), "/users null hi");
});

test("a Vue Router history shows the short path and routes the long one", () => {
  const calls = [];
  let listener;
  const inner = {
    base: "",
    location: "/users",
    state: {},
    push: (to) => calls.push(to),
    replace: (to) => calls.push(to),
    listen: (fn) => (listener = fn),
    createHref: (p) => p,
  };
  const history = forVue(inner, config, "admin.shop.test");
  assert.equal(history.location, "/admin/users");
  history.push("/admin/orders");
  assert.deepEqual(calls, ["/orders"]);
  assert.equal(history.createHref("/admin"), "/");
  history.listen((to, from) => assert.deepEqual([to, from], ["/admin/a", "/admin/b"]));
  listener("/a", "/b", {});
});
