import { docSlugs } from "@/lib/docs";
import { docMarkdown } from "@/lib/docs-markdown";
import { llmsGuide } from "@/lib/llms";
import { absoluteUrl } from "@/lib/seo";

/** The whole documentation in one file, for assistants. */
export const dynamic = "force-static";

export async function GET() {
	const articles = await Promise.all(
		docSlugs.map(
			async (slug) =>
				`Source: ${absoluteUrl(`/docs/${slug}`, "en")}\n\n${(await docMarkdown("en", slug)).trim()}`,
		),
	);
	return new Response(
		`${[await llmsGuide(), ...articles].join("\n\n---\n\n")}\n`,
		{ headers: { "Content-Type": "text/plain; charset=utf-8" } },
	);
}
