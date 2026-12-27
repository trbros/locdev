import { hasLocale } from "next-intl";
import { routing } from "@/i18n/routing";
import { docSlugs, isDocSlug } from "@/lib/docs";
import { docMarkdown } from "@/lib/docs-markdown";
import { absoluteUrl } from "@/lib/seo";

/** `/en/docs/doctor.md` (next.config.ts), the article without the page. */
export const dynamic = "force-static";
export const dynamicParams = false;
export function generateStaticParams() {
	return routing.locales.flatMap((locale) =>
		docSlugs.map((slug) => ({ locale, file: `${slug}.md` })),
	);
}
export async function GET(
	_request: Request,
	{ params }: { params: Promise<{ locale: string; file: string }> },
) {
	const { locale, file } = await params;
	const slug = file.replace(/\.md$/, "");
	if (!hasLocale(routing.locales, locale) || !isDocSlug(slug))
		return new Response(null, { status: 404 });
	return new Response(await docMarkdown(locale, slug), {
		headers: {
			"Content-Type": "text/markdown; charset=utf-8",
			// Search engines show the page, not this copy of it.
			Link: `<${absoluteUrl(`/docs/${slug}`, locale)}>; rel="canonical"`,
		},
	});
}
