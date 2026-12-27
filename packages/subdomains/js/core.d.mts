// @locdev/subdomains 0.1.0, https://locdev.app/docs/subdomains
export interface SubdomainsConfig {
  domains?: string[];
  routes?: Record<string, string>;
  ignore?: string[];
  trailingSlash?: boolean;
}
export interface Resolved {
  /** `""` on the site itself. */
  subdomain: string;
  /** What the rule's `*` stood for. */
  value: string;
  /** Where the subdomain's pages live, or `null` without a rule. */
  target: string | null;
  /** The path (with its query) the app should route. */
  path: string;
}
export const HEADER: "x-subdomain";
export function subdomainOf(host: string | null | undefined, domains?: string[]): string | null;
export function resolve(host: string | null | undefined, url: string, config: SubdomainsConfig): Resolved;
export function publicPath(host: string, path: string, config: SubdomainsConfig): string;
