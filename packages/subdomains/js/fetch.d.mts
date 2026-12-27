// @locdev/subdomains 0.1.0, https://locdev.app/docs/subdomains
import type { SubdomainsConfig } from "./core.mjs";
export function subdomains<Rest extends unknown[], Result>(
  handler: (request: Request, ...rest: Rest) => Result,
  config: SubdomainsConfig,
): (request: Request, ...rest: Rest) => Result;
