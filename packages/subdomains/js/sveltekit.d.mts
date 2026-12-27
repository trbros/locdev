// @locdev/subdomains 0.1.0, https://locdev.app/docs/subdomains
import type { SubdomainsConfig } from "./core.mjs";
export function subdomains(config: SubdomainsConfig): (event: { url: URL }) => string;
