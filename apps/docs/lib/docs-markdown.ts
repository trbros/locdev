import "server-only";
import cli from "@/generated/cli.json";
import frameworks from "@/generated/frameworks.json";
import starters from "@/generated/starters.json";
import { type DocSlug, getDoc } from "./docs";
import { articleMarkdown } from "./markdown-export";
import { shotUrl } from "./screenshots";
import { absoluteUrl, siteOrigin } from "./seo";

const generated = {
	cli: () =>
		cli.categories
			.map(
				({ label, commands }) =>
					`## ${label}\n\n${commands.map(({ usage, about }) => `- \`${usage}\`: ${about}`).join("\n")}`,
			)
			.join("\n\n"),
	frameworks: () =>
		frameworks.definitions.map(({ name }) => `- ${name}`).join("\n"),
	starters: () =>
		starters
			.map(({ name, description }) => `- ${name}: ${description}`)
			.join("\n"),
};

/** An article as plain Markdown that stands on its own, for assistants and
 *  `curl`: full addresses, and lists where the page has generated tables. */
export async function docMarkdown(locale: string, slug: DocSlug) {
	return articleMarkdown(await getDoc(locale, slug), {
		link: (path) => absoluteUrl(path, locale),
		screenshot: (name) => {
			const url = shotUrl(locale, "light", name);
			return url && `${siteOrigin}${url}`;
		},
		generated: (name) => generated[name](),
	});
}
