"use client";

import { usePathname } from "next/navigation";

const host = new URL(
	process.env.NEXT_PUBLIC_SITE_URL ?? "https://www.locdev.app",
).host;

/** The request that just failed, the way a terminal would show it. */
export function MissingRequest() {
	return (
		<div className="terminal missing-request" aria-hidden="true">
			<p>
				<span>$</span> curl -I https://{host}
				{usePathname()}
			</p>
			<p>
				HTTP/2 <b>404</b>
			</p>
		</div>
	);
}
