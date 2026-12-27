// @locdev/subdomains 0.1.0, https://locdev.app/docs/subdomains
// `import "./subdomains/node.mjs"` anywhere in a Node.js server (Express,
// Fastify, Koa, NestJS, Hono, plain http…): every HTTP server of the process
// gets its requests with the subdomain's path, before the framework routes them.
import http from "node:http";
import https from "node:https";

import config from "./config.json" with { type: "json" };
import { HEADER, resolve } from "./core.mjs";

const DONE = Symbol.for("locdev.subdomains");

function rewrite(request) {
  if (!request || typeof request.url !== "string" || request[DONE]) return;
  request[DONE] = true;
  const { subdomain, path } = resolve(request.headers.host, request.url, config);
  request.url = path;
  // Both lists: some frameworks read the raw one.
  delete request.headers[HEADER];
  const raw = request.rawHeaders;
  for (let i = raw.length - 2; i >= 0; i -= 2) if (raw[i].toLowerCase() === HEADER) raw.splice(i, 2);
  if (subdomain) {
    request.headers[HEADER] = subdomain;
    raw.push(HEADER, subdomain);
  }
}

for (const { prototype } of [http.Server, https.Server]) {
  if (Object.hasOwn(prototype, DONE)) continue;
  const emit = prototype.emit;
  prototype.emit = function (event, request, ...rest) {
    if (event === "request" || event === "upgrade" || event === "checkContinue") rewrite(request);
    return emit.call(this, event, request, ...rest);
  };
  prototype[DONE] = true;
}
