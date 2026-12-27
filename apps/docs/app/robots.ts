import type { MetadataRoute } from "next";
import { siteOrigin } from "@/lib/seo";

/** AI search and assistants. `*` already lets them in; they are named because
 *  some of them (OpenAI's documentation, for one) ask to be. */
const assistants = [
	"OAI-SearchBot",
	"ChatGPT-User",
	"GPTBot",
	"Claude-SearchBot",
	"Claude-User",
	"ClaudeBot",
	"PerplexityBot",
	"Perplexity-User",
	"Google-Extended",
	"Applebot-Extended",
];

export default function robots(): MetadataRoute.Robots {
	return {
		rules: [
			{ userAgent: "*", allow: "/", disallow: "/api/" },
			{ userAgent: assistants, allow: "/", disallow: "/api/" },
		],
		sitemap: `${siteOrigin}/sitemap.xml`,
	};
}
