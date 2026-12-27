import assert from "node:assert/strict";
import test from "node:test";
import { articleMarkdown } from "../lib/markdown-export.ts";

const site = {
	link: (path) => `https://example.com/en${path}`,
	screenshot: (name) =>
		name === "gone" ? null : `https://example.com/${name}.webp`,
	generated: (name) => `(${name})`,
};

test("an exported article has full addresses and no site-only markers", () => {
	assert.equal(
		articleMarkdown(
			"[Doctor](/docs/doctor#fix) [out](https://a.b) [here](#top)\n\n![App](screenshot:app)\n![Old](screenshot:gone)\n<!-- generated:cli -->\n",
			site,
		),
		"[Doctor](https://example.com/en/docs/doctor#fix) [out](https://a.b) [here](#top)\n\n![App](https://example.com/app.webp)\nOld\n(cli)\n",
	);
});

test("an exported article keeps its code blocks as they are", () => {
	const code = "```md\n[a](/docs/cli)\n<!-- generated:cli -->\n```\n";
	assert.equal(articleMarkdown(code, site), code);
});
