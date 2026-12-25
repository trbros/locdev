import type { MetadataRoute } from "next";
import { routing } from "@/i18n/routing";
import { docSlugs } from "@/lib/docs";
import { getReleaseFeed } from "@/lib/github-releases";
import { selectRelease } from "@/lib/releases";
import { route } from "@/lib/routes.generated";
import { absoluteUrl, languageAlternates, seoPages } from "@/lib/seo";
import { privacyConfirmed, siteInformation } from "@/lib/site-information";

export const revalidate = 3600;

export default async function sitemap(): Promise<MetadataRoute.Sitemap> {
	const { releases } = await getReleaseFeed();
	const release = selectRelease(releases, "stable");
	// These change with every release; no date is given for the others, since
	// a made-up one teaches search engines to ignore the field.
	const released = ["/changelog", "/download"];
	const pages = [
		...seoPages
			.filter(
				(page) =>
					(page !== "privacy" || privacyConfirmed) &&
					(page !== "security" || siteInformation.securityContact),
			)
			.map((page) => (page === "home" ? "/" : `/${page}`)),
		...docSlugs.map((slug) => route("docs.$slug", { slug })),
	];
	return pages.flatMap((path) =>
		routing.locales.map((locale) => ({
			url: absoluteUrl(path, locale),
			...(release && released.includes(path)
				? { lastModified: release.publishedAt }
				: {}),
			alternates: { languages: languageAlternates(path) },
		})),
	);
}
