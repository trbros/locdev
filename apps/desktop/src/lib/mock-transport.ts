// Subdomain transport for the mock backend. Laravel sites route by host
// themselves; the others get a Next.js plan. The real one is `locdev-subdomains`.

import { DaemonError } from "./errors";
import type { TransportConfig, TransportPlan } from "./protocol";

const saved = new Map<string, TransportConfig>();

type Request =
  | { type: "subdomain_transport"; name: string; config?: TransportConfig }
  | { type: "subdomain_transport_apply"; name: string; config: TransportConfig; hash: string };

const proxy = `import { NextResponse } from "next/server";

import rules from "./subdomains/config.json";
import { subdomains } from "./subdomains/next.mjs";

export const proxy = subdomains(rules, NextResponse);
`;

export function handleTransport(req: Request, framework: string): { type: "subdomain_transport" } & TransportPlan {
  const base = { type: "subdomain_transport" as const, framework, files: [], steps: [], warnings: [], suggested: {} };
  if (framework.startsWith("Laravel"))
    return {
      ...base,
      support: "native",
      state: "none",
      note: "Laravel routes by host: `Route::domain('admin.'.config('app.domain'))->group(…)`, which also takes a variable subdomain.",
      docs: "https://laravel.com/docs/routing#route-group-subdomain-routing",
      config: { domains: [], routes: {} },
      hash: "",
    };
  const bad = Object.entries(req.config?.routes ?? {}).find(([, path]) => !path.startsWith("/"));
  if (bad) throw new DaemonError("app", `\`${bad[1]}\` isn't a path of the app: use \`/admin\``, "INVALID_INPUT");
  if (req.type === "subdomain_transport_apply") saved.set(req.name, req.config);
  const current = saved.get(req.name);
  const config = req.config ?? current ?? { domains: [], routes: {} };
  const written = JSON.stringify(config) === JSON.stringify(current);
  const empty = Object.keys(config.routes).length === 0;
  const file = (path: string, content: string, library: boolean) => ({ path, content, diff: null, library });
  return {
    ...base,
    support: "automatic",
    state: current ? "ready" : "none",
    note: null,
    docs: null,
    config,
    suggested: { admin: "/admin" },
    files:
      written || empty
        ? []
        : [
            ...(current
              ? []
              : [
                  file("subdomains/core.mjs", "// @locdev/subdomains\n", true),
                  file("subdomains/next.mjs", "// @locdev/subdomains\n", true),
                ]),
            file("subdomains/config.json", `${JSON.stringify(config, null, 2)}\n`, false),
            ...(current ? [] : [file("proxy.ts", proxy, false)]),
          ],
    warnings:
      empty || config.domains.length > 0
        ? []
        : [
            "No production domain yet: the subdomains work on this computer, and once deployed only the main site answers.",
          ],
    hash: JSON.stringify(config),
  };
}
