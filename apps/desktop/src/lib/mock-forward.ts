// Ports of other programs for the mock backend: two containers, a Vite
// started by hand and a database.

import { DaemonError } from "./errors";
import type { ForwardRequest, OpenPort, Response } from "./protocol";

const open: OpenPort[] = [
  { port: 8001, process: null, container: "billing-web-1", image: "nginx:alpine", suggested: "billing", web: true },
  { port: 8025, process: null, container: "metabase", image: "metabase/metabase", suggested: "metabase", web: true },
  { port: 5173, process: "node", container: null, image: null, suggested: "playground", web: true },
  { port: 5433, process: null, container: "billing-db-1", image: "postgres:17", suggested: "billing-db", web: false },
].map((p) => ({ ...p, url: `https://${p.port}.test` }));

let ask = true;
const later = new Set<number>();
const never = new Set<number>();

/** `?offer` starts with two servers to ask about; otherwise nothing interrupts. */
export function offers(): OpenPort[] {
  if (!ask || !new URLSearchParams(window.location.search).has("offer")) return [];
  const taken = new Set(forwards.values());
  return open.filter((o) => o.web && !taken.has(o.port) && !later.has(o.port) && !never.has(o.port));
}

const forwards = new Map<string, number>([["reports", 8025]]);

export function handleForward(req: ForwardRequest, isSite: (name: string) => boolean): Response {
  if (req.type === "forward_set") {
    const name = req.name?.trim().toLowerCase() || open.find((o) => o.port === req.port)?.suggested;
    if (!name || !/^[a-z0-9]([a-z0-9-]*[a-z0-9])?$/.test(name)) {
      throw new DaemonError(
        "app",
        "project name may only contain letters, digits and '-', and must start and end with a letter or digit",
        "INVALID_INPUT",
      );
    }
    if (isSite(name)) throw new DaemonError("app", `a project named '${name}' already exists`, "ALREADY_EXISTS");
    forwards.set(name, req.port);
  }
  if (req.type === "forward_remove" && !forwards.delete(req.name)) {
    throw new DaemonError("app", `no port is served as '${req.name}'`, "NOT_FOUND");
  }
  if (req.type === "forward_skip") (req.forever ? never : later).add(req.port);
  if (req.type === "forward_ask") {
    ask = req.enabled;
    if (ask) {
      never.clear();
      later.clear();
    }
  }
  return {
    type: "forwards",
    ask,
    skipped: never.size,
    forwards: [...forwards].sort().map(([name, port]) => {
      const found = open.find((o) => o.port === port);
      return {
        name,
        port,
        domain: `${name}.test`,
        url: `https://${name}.test`,
        https_url: `https://${name}.test`,
        listening: !!found,
        source: found?.container ?? found?.process ?? null,
      };
    }),
    open: structuredClone(open),
  };
}
