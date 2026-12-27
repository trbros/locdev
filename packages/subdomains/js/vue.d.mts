// @locdev/subdomains 0.1.0, https://locdev.app/docs/subdomains
import type { RouterHistory } from "vue-router";
import type { SubdomainsConfig } from "./core.mjs";
export function subdomains(history: RouterHistory, config: SubdomainsConfig, host?: string): RouterHistory;
