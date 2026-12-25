import { setRequestLocale } from "next-intl/server";
import type { ReactNode } from "react";
import { SiteFooter } from "@/components/layout/site-footer";
import { SiteHeader } from "@/components/layout/site-header";
export default async function SiteLayout({
	children,
	params,
}: {
	children: ReactNode;
	params: Promise<{ locale: string }>;
}) {
	setRequestLocale((await params).locale);
	return (
		<div className="site-shell">
			<SiteHeader />
			<main id="main-content" tabIndex={-1}>
				{children}
			</main>
			<SiteFooter />
		</div>
	);
}
