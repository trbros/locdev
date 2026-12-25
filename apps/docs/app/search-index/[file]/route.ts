import { hasLocale } from "next-intl";
import { routing } from "@/i18n/routing";
import { getDocsSearchIndex } from "@/lib/docs-search-index";

/** The docs index as a static file per language (`/search-index/en.json`), so
 *  pages don't carry it: the search dialog fetches it when it opens. */
export const dynamic = "force-static";
export const dynamicParams = false;
export function generateStaticParams() {
	return routing.locales.map((locale) => ({ file: `${locale}.json` }));
}
export async function GET(
	_request: Request,
	{ params }: { params: Promise<{ file: string }> },
) {
	const locale = (await params).file.replace(/\.json$/, "");
	if (!hasLocale(routing.locales, locale))
		return new Response(null, { status: 404 });
	return Response.json(await getDocsSearchIndex(locale));
}
