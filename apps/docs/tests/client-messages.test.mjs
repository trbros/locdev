import assert from "node:assert/strict";
import { globSync, readFileSync } from "node:fs";
import test from "node:test";

test("every namespace read in the browser is sent to it", () => {
	const sources = globSync("{app,components}/**/*.tsx", {
		cwd: new URL("..", import.meta.url),
	}).map((file) =>
		readFileSync(new URL(`../${file}`, import.meta.url), "utf8"),
	);
	const all = sources.join("\n");
	const shared = all.match(/const shared = \[([^\]]+)\]/)[1];
	const perPage = [...all.matchAll(/namespaces=\{\[([^\]]+)\]\}/g)]
		.map((match) => match[1])
		.join(",");
	const sent = new Set(
		`${shared},${perPage}`.match(/"[\w.]+"/g).map((name) => name.slice(1, -1)),
	);
	for (const [, name] of all.matchAll(/useTranslations\("([\w.]+)"\)/g))
		assert.ok(sent.has(name), `${name} is not in ClientMessages`);
});
