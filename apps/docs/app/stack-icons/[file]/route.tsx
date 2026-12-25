import type { ComponentType, SVGProps } from "react";
import {
	Angular,
	Astro,
	Bun,
	Deno,
	Django,
	DotNet,
	Elysiajs,
	Ember,
	Expressjs,
	FastAPI,
	Fastify,
	Flask,
	Gatsby,
	Go,
	Hono,
	HTML5,
	Hugo,
	Instagram,
	Java,
	JavaScript,
	Laravel,
	Linux,
	Nestjs,
	Nextjs,
	Nodejs,
	Nuxt,
	PHP,
	Preact,
	Python,
	Qwik,
	Rails,
	React,
	Redwoodjs,
	Remix,
	Ruby,
	Rust,
	Solidjs,
	Spring,
	Svelte,
	TypeScript,
	Vite,
	Vue,
	WordPress,
} from "@/components/icons";

const icons = {
	Angular,
	Astro,
	Bun,
	Deno,
	Django,
	DotNet,
	Elysiajs,
	Ember,
	Expressjs,
	FastAPI,
	Fastify,
	Flask,
	Gatsby,
	Go,
	HTML5,
	Hono,
	Hugo,
	Instagram,
	Java,
	JavaScript,
	Laravel,
	Linux,
	Nestjs,
	Nextjs,
	Nodejs,
	Nuxt,
	PHP,
	Preact,
	Python,
	Qwik,
	Rails,
	React,
	Redwoodjs,
	Remix,
	Ruby,
	Rust,
	Solidjs,
	Spring,
	Svelte,
	TypeScript,
	Vite,
	Vue,
	WordPress,
};

/** Each stack's logo as a file, one per theme, so pages carry a link instead of
 *  the drawing. `components/stacks/stack-icon.tsx` shows them. */
export const dynamic = "force-static";
export const dynamicParams = false;

const themes = ["light", "dark"] as const;
const files = Object.entries(icons).flatMap(([name, Icon]) =>
	themes.map((theme) => ({
		file: `${name.toLowerCase()}-${theme}.svg`,
		theme,
		Icon: Icon as ComponentType<SVGProps<SVGSVGElement>>,
	})),
);

export function generateStaticParams() {
	return files.map(({ file }) => ({ file }));
}

export async function GET(
	_: Request,
	{ params }: { params: Promise<{ file: string }> },
) {
	const { file } = await params;
	const icon = files.find((item) => item.file === file);
	if (!icon) return new Response(null, { status: 404 });
	const { renderToStaticMarkup } = await import("react-dom/server");
	// Logos with a dark version render both drawings, the light one first.
	const drawings = renderToStaticMarkup(<icon.Icon />).split(/(?<=<\/svg>)/);
	const svg = drawings.at(icon.theme === "dark" ? -1 : 0) as string;
	return new Response(
		svg
			.replace(/ xmlns(:xlink)?="[^"]*"/g, "")
			.replace(
				"<svg",
				'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"',
			)
			.replaceAll("currentColor", icon.theme === "dark" ? "#fff" : "#17191e"),
		{
			headers: {
				"Content-Type": "image/svg+xml",
				"Cache-Control": "public, max-age=86400, stale-while-revalidate=604800",
			},
		},
	);
}
