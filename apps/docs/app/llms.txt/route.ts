import { getTranslations } from "next-intl/server";
import { appVersion } from "@/lib/app-version";
import { docGroups } from "@/lib/docs";
import { getDocLabels } from "@/lib/docs-labels";
import { repository } from "@/lib/repository";
import { route } from "@/lib/routes.generated";
import { absoluteUrl, seoPages } from "@/lib/seo";

/** The site's map in plain text, for assistants (https://llmstxt.org). */
export const dynamic = "force-static";

export async function GET() {
	const t = await getTranslations({ locale: "en", namespace: "Seo" });
	const labels = getDocLabels("en");
	const lines = [
		"# LocDev",
		"",
		`> ${t("home.description")}`,
		"",
		`Current version: ${appVersion}. License: Apache-2.0. Source: ${repository.url}`,
		"",
		"## Pages",
		"",
		...seoPages.map(
			(page) =>
				`- [${t(`${page}.title`)}](${absoluteUrl(page === "home" ? "/" : `/${page}`, "en")}): ${t(`${page}.description`)}`,
		),
		...docGroups.flatMap((group) => [
			"",
			`## Docs: ${labels.groups[group.id]}`,
			"",
			...group.slugs.map(
				(slug) =>
					`- [${labels.titles[slug]}](${absoluteUrl(route("docs.$slug", { slug }), "en")}): ${labels.descriptions[slug]}`,
			),
		]),
		"",
	];
	return new Response(lines.join("\n"), {
		headers: { "Content-Type": "text/plain; charset=utf-8" },
	});
}
