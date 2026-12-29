import type { Metadata } from "next";
import { getTranslations } from "next-intl/server";
import {
	type AppLocale,
	languageTags,
	localizedPathname,
} from "@/i18n/locales";
import { routing } from "@/i18n/routing";
import { repository } from "./repository";

export type LocaleParams = { params: Promise<{ locale: string }> };

/** The public address, also where the variable isn't set (Vercel's previews):
 *  a build must never publish links to localhost. */
export const siteOrigin = (
	process.env.NEXT_PUBLIC_SITE_URL?.trim() || "https://www.locdev.app"
).replace(/\/$/, "");

/** Social images come from the deployment itself on a preview, where the public
 *  site may not have them yet. */
const imageOrigin =
	process.env.VERCEL_ENV === "preview" && process.env.VERCEL_BRANCH_URL
		? `https://${process.env.VERCEL_BRANCH_URL}`
		: siteOrigin;
export const socialImage = (locale: string, name: string) =>
	`${imageOrigin}/og/${locale}/${name}.png`;

/** The indexable pages with their own title and description (Seo messages). */
export const seoPages = [
	"home",
	"features",
	"stacks",
	"services",
	"download",
	"docs",
	"get-started",
	"configure",
	"compare",
	"changelog",
	"faq",
	"about",
	"support",
	"contact",
	"contribute",
	"donate",
	"privacy",
	"mobile-privacy",
	"terms",
	"security",
	"license",
] as const;
export type SeoPage = (typeof seoPages)[number];

const ogLocales: Record<AppLocale, string> = {
	"pt-BR": "pt_BR",
	en: "en_US",
	es: "es_ES",
	ja: "ja_JP",
};

export function absoluteUrl(path: string, locale: string) {
	return `${siteOrigin}${localizedPathname(path, locale as AppLocale)}`;
}

/** Every language's address for a page, for hreflang and the sitemap. */
export function languageAlternates(path: string): Record<string, string> {
	return {
		...Object.fromEntries(
			routing.locales.map((locale) => [
				languageTags[locale],
				absoluteUrl(path, locale),
			]),
		),
		// Without a prefix the address picks the visitor's language (proxy.ts).
		"x-default": `${siteOrigin}${path}`,
	};
}

/** Canonical, hreflang and social tags for one page in one language. */
export function buildMetadata({
	locale,
	path,
	title,
	description,
	image,
	type = "website",
	bareTitle = false,
	markdown = false,
}: {
	locale: string;
	path: string;
	title: string;
	description: string;
	/** Name of the social image, served by app/og. */
	image: string;
	type?: "website" | "article";
	/** The title already carries the product's name. */
	bareTitle?: boolean;
	/** The page also exists in Markdown, at the same address plus `.md`. */
	markdown?: boolean;
}): Metadata {
	const url = absoluteUrl(path, locale);
	const images = [
		{
			url: socialImage(locale, image),
			width: 1200,
			height: 630,
			alt: title,
			type: "image/png",
		},
	];
	return {
		title: bareTitle || title.includes("LocDev") ? { absolute: title } : title,
		description,
		alternates: {
			canonical: url,
			languages: languageAlternates(path),
			...(markdown ? { types: { "text/markdown": `${url}.md` } } : {}),
		},
		openGraph: {
			type,
			url,
			title,
			description,
			siteName: "LocDev",
			locale: ogLocales[locale as AppLocale],
			alternateLocale: routing.locales
				.filter((item) => item !== locale)
				.map((item) => ogLocales[item]),
			images,
		},
		twitter: { card: "summary_large_image", title, description, images },
	};
}

/** `generateMetadata` for a page listed in `seoPages`. */
export function pageMetadata(page: SeoPage) {
	return async ({ params }: LocaleParams): Promise<Metadata> => {
		const { locale } = await params;
		const t = await getTranslations({ locale, namespace: "Seo" });
		return buildMetadata({
			locale,
			path: page === "home" ? "/" : `/${page}`,
			title: t(`${page}.title`),
			description: t(`${page}.description`),
			image: page,
		});
	};
}

/** Name, address and publisher shared by the structured data of every page. */
export const publisher = {
	"@type": "Organization",
	"@id": `${siteOrigin}/#publisher`,
	name: "triooo",
	url: process.env.NEXT_PUBLIC_TRIOOO_SITE_URL,
	logo: `${siteOrigin}/logo.png`,
	sameAs: [repository.url],
};

export function breadcrumbs(
	locale: string,
	items: { name: string; path: string }[],
) {
	return {
		"@type": "BreadcrumbList",
		itemListElement: items.map(({ name, path }, index) => ({
			"@type": "ListItem",
			position: index + 1,
			name,
			item: absoluteUrl(path, locale),
		})),
	};
}
