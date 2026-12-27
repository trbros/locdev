type Generated = "cli" | "frameworks" | "starters";

/** Replaces what only the site's renderer understands in an article. Code
 *  blocks stay as they are. */
export function articleMarkdown(
	source: string,
	site: {
		link: (path: string) => string;
		screenshot: (name: string) => string | null;
		generated: (name: Generated) => string;
	},
): string {
	return source
		.split(/(^```[\s\S]*?^```)/m)
		.map((part, index) =>
			index % 2
				? part
				: part
						.replace(
							/!\[([^\]]*)\]\(screenshot:([a-z0-9-]+)\)/g,
							(_, alt: string, name: string) => {
								const url = site.screenshot(name);
								return url ? `![${alt}](${url})` : alt;
							},
						)
						.replace(
							/<!-- generated:(cli|frameworks|starters) -->/g,
							(_, name: Generated) => site.generated(name),
						)
						.replace(
							/\]\((\/(?!\/)[^)\s]*)\)/g,
							(_, path: string) => `](${site.link(path)})`,
						),
		)
		.join("");
}
