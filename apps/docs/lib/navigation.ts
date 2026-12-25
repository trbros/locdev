import type { DocSlug } from "./docs-labels";

/** Site pages by purpose. Labels come from the `Nav` messages, one-line
 *  descriptions from `MegaMenu.descriptions`. */
export const productMenu = [
	{
		key: "product",
		items: [
			{ path: "/features", key: "features" },
			{ path: "/services", key: "services" },
			{ path: "/compare", key: "compare" },
		],
	},
	{
		key: "start",
		items: [
			{ path: "/get-started", key: "getStarted" },
			{ path: "/download", key: "download" },
			{ path: "/configure", key: "configure" },
		],
	},
	{
		key: "project",
		items: [
			{ path: "/about", key: "about" },
			{ path: "/contribute", key: "contribute" },
			{ path: "/donate", key: "donate" },
			{ path: "/contact", key: "contact" },
		],
	},
] as const;

export const docsMenuGuides = [
	"getting-started",
	"installation",
	"sites",
	"domains",
	"https",
	"runtimes",
	"cli",
] as const satisfies readonly DocSlug[];

export const helpMenu = [
	{ path: "/support", key: "support" },
	{ path: "/faq", key: "faq" },
	{ path: "/security", key: "security" },
] as const;
