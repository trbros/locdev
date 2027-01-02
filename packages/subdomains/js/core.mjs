// @locdev/subdomains 0.1.0, https://locdev.app/docs/subdomains
// Subdomains for apps that only route by path: `admin.shop.com/users` is
// answered by the app's own `/admin/users`. Same rules on your computer
// (`admin.shop.test`) and in production, no dependencies, no LocDev at runtime.
//
// config.json:
//   domains  the site's own domains in production ("shop.com")
//   routes   subdomain -> path. "admin", "*.eu" or "*" (any other); the target
//            may use `:subdomain`, what the `*` stands for
//   ignore   paths that stay as they are on every subdomain ("/webhooks")

/** Domains of this computer: LocDev serves a site at `<name>.test`. */
const LOCAL = ["test", "localhost"];
const LABEL = /^[a-z0-9]([a-z0-9-]*[a-z0-9])?$/;
/** What the dev servers and bundlers serve for every page. */
const INTERNAL =
	/^\/(_next|_nuxt|_astro|_app|_svelte|_vercel|_image|_ipx|_server-islands|node_modules|\.well-known|\.svelte-kit|cdn-cgi)(\/|$)|^\/(@|__)/;
const ASSET =
	/\.(js|mjs|cjs|jsx|ts|mts|tsx|vue|svelte|astro|css|scss|sass|less|map|wasm|png|jpe?g|gif|svg|webp|avif|ico|bmp|woff2?|ttf|otf|eot|mp3|mp4|webm|ogg|webmanifest)$/i;

/** Drops trailing slashes. A loop, because `/\/+$/` is quadratic on `////…x`. */
function trimSlashes(path) {
	let end = path.length;
	while (end > 0 && path[end - 1] === "/") end--;
	return path.slice(0, end);
}

/** `api.shop.com` -> `api`; `""` on the site's own domain, `null` on any other host. */
export function subdomainOf(host, domains = []) {
	const name = String(host ?? "")
		.trim()
		.toLowerCase()
		.replace(/:\d+$/, "")
		.replace(/\.$/, "");
	const labels = name.split(".");
	if (
		name.length > 253 ||
		!labels.every((label) => label.length <= 63 && LABEL.test(label))
	)
		return null;
	const own = domains
		.map((domain) => String(domain).toLowerCase())
		.filter((domain) => name === domain || name.endsWith(`.${domain}`))
		.sort((a, b) => b.length - a.length)[0];
	if (own) return name.slice(0, -own.length).replace(/\.$/, "");
	if (labels.length > 1 && LOCAL.includes(labels.at(-1)))
		return labels.slice(0, -2).join(".");
	return null;
}

/** The part of `sub` the pattern's `*` stands for, or `null` when it doesn't match. */
function match(pattern, sub) {
	if (pattern === "*") return sub;
	if (!pattern.startsWith("*.")) return pattern === sub ? sub : null;
	const rest = pattern.slice(1);
	return sub.length > rest.length && sub.endsWith(rest)
		? sub.slice(0, -rest.length)
		: null;
}

/** Exact names win, then the longest wildcard; `*` alone is the last. */
const rank = (pattern) =>
	pattern === "*"
		? 0
		: pattern.split(".").length + (pattern.startsWith("*.") ? 0 : 1000);

const under = (path, base) => path === base || path.startsWith(`${base}/`);

/**
 * What the app should answer for `url` (a path, with its query) on `host`:
 * `subdomain` (`""` on the site itself), `value` (what `*` stood for), `target`
 * (where its pages live, or `null`) and `path`, the one to route.
 */
export function resolve(host, url, config) {
	const subdomain = subdomainOf(host, config.domains) ?? "";
	const same = { subdomain, value: subdomain, target: null, path: url };
	if (!subdomain) return same;
	const [pattern, target] =
		Object.entries(config.routes ?? {})
			.filter(([pattern]) => match(pattern, subdomain) !== null)
			// `www` is the site itself, unless a rule names it.
			.filter(([pattern]) => subdomain !== "www" || pattern !== "*")
			.sort(([a], [b]) => rank(b) - rank(a))[0] ?? [];
	if (pattern === undefined) return same;
	const value = match(pattern, subdomain);
	const base = trimSlashes(target.replaceAll(":subdomain", value));
	const at = url.search(/[?#]/);
	const pathname = at < 0 ? url : url.slice(0, at);
	const rest = at < 0 ? "" : url.slice(at);
	const found = { subdomain, value, target: base || "/", path: url };
	if (
		!base ||
		!pathname.startsWith("/") ||
		// Links the framework writes by itself already have the prefix.
		under(pathname, base) ||
		INTERNAL.test(pathname) ||
		ASSET.test(pathname) ||
		(config.ignore ?? []).some((path) => under(pathname, trimSlashes(path)))
	)
		return found;
	const end = pathname === "/" && !config.trailingSlash ? "" : pathname;
	return { ...found, path: `${base}${end}${rest}` };
}

/** The address the browser shows for one of the app's paths: `/admin/users` -> `/users`. */
export function publicPath(host, path, config) {
	const { target } = resolve(host, "/", config);
	if (!target || target === "/") return path;
	const at = path.search(/[?#]/);
	const pathname = at < 0 ? path : path.slice(0, at);
	if (!under(pathname, target)) return path;
	return `${pathname.slice(target.length) || "/"}${at < 0 ? "" : path.slice(at)}`;
}

/** The request header that carries the subdomain to the app. Whatever the client sent is dropped. */
export const HEADER = "x-subdomain";
