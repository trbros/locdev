// @locdev/subdomains 0.1.0, https://locdev.app/docs/subdomains
import { HEADER, resolve } from "./core.mjs";

/** For Next.js' `proxy.ts` (`middleware.ts` up to 15). `NextResponse` comes from the app's own Next. */
export function subdomains(config, NextResponse) {
  return (request) => {
    const url = request.nextUrl.clone();
    const { subdomain, path } = resolve(request.headers.get("host"), url.pathname, config);
    const headers = new Headers(request.headers);
    headers.delete(HEADER);
    if (subdomain) headers.set(HEADER, subdomain);
    if (path === url.pathname) return NextResponse.next({ request: { headers } });
    url.pathname = path;
    return NextResponse.rewrite(url, { request: { headers } });
  };
}
