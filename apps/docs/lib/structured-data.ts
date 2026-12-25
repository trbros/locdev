import { getTranslations } from "next-intl/server";
import { faqParagraphs } from "@/components/faq/faq-answer";
import type { FaqEntry } from "@/components/faq/faq-list";
import { languageTags } from "@/i18n/locales";
import { appVersion } from "./app-version";
import { getReleaseFeed } from "./github-releases";
import { selectRelease } from "./releases";
import { repository } from "./repository";
import { absoluteUrl, publisher, siteOrigin, socialImage } from "./seo";

/** schema.org for the site's home: only facts the page itself states. */
export async function homeGraph(locale: string) {
	const [t, { releases }] = await Promise.all([
		getTranslations({ locale, namespace: "Seo" }),
		getReleaseFeed(),
	]);
	const release = selectRelease(releases, "stable");
	return [
		publisher,
		{
			"@type": "WebSite",
			"@id": `${siteOrigin}/#website`,
			name: "LocDev",
			url: siteOrigin,
			inLanguage: Object.values(languageTags),
			publisher: { "@id": publisher["@id"] },
		},
		{
			"@type": "SoftwareApplication",
			"@id": `${siteOrigin}/#app`,
			name: "LocDev",
			description: t("home.description"),
			url: absoluteUrl("/", locale),
			applicationCategory: "DeveloperApplication",
			operatingSystem: "Windows, macOS, Linux",
			softwareVersion: appVersion.replace(/^v/, ""),
			...(release ? { datePublished: release.publishedAt } : {}),
			downloadUrl: absoluteUrl("/download", locale),
			releaseNotes: absoluteUrl("/changelog", locale),
			license: "https://www.apache.org/licenses/LICENSE-2.0",
			isAccessibleForFree: true,
			offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
			image: socialImage(locale, "home"),
			screenshot: socialImage(locale, "home"),
			inLanguage: Object.values(languageTags),
			publisher: { "@id": publisher["@id"] },
			sameAs: [repository.url],
		},
	];
}

export function faqGraph(entries: Pick<FaqEntry, "question" | "answer">[]) {
	return {
		"@type": "FAQPage",
		mainEntity: entries.map(({ question, answer }) => ({
			"@type": "Question",
			name: question,
			acceptedAnswer: {
				"@type": "Answer",
				text: faqParagraphs(answer).join(" ").replaceAll("`", ""),
			},
		})),
	};
}
