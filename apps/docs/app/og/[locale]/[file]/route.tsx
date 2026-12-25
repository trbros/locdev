import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { ImageResponse } from "next/og";
import { hasLocale } from "next-intl";
import { getTranslations } from "next-intl/server";
import { routing } from "@/i18n/routing";
import { docSlugs, isDocSlug } from "@/lib/docs";
import { getDocLabels } from "@/lib/docs-labels";
import { type SeoPage, seoPages } from "@/lib/seo";

/** Social images (1200×630), one per page and language, drawn at build time:
 *  /og/en/compare.png, /og/ja/docs-mailbox.png. */
export const dynamic = "force-static";
export const dynamicParams = false;

export function generateStaticParams() {
	return routing.locales.flatMap((locale) =>
		[...seoPages, ...docSlugs.map((slug) => `docs-${slug}`)].map((name) => ({
			locale,
			file: `${name}.png`,
		})),
	);
}

const asset = (name: string) =>
	readFile(join(process.cwd(), "assets", "og", name));
const picture = async (path: Promise<Buffer>) =>
	`data:image/png;base64,${(await path).toString("base64")}`;
// The product itself is the best picture for these; the rest get the title.
const withApp: readonly string[] = ["home", "features", "download"];

export async function GET(
	_request: Request,
	{ params }: { params: Promise<{ locale: string; file: string }> },
) {
	const { locale, file } = await params;
	const name = file.replace(/\.png$/, "");
	const slug = name.replace(/^docs-/, "");
	const isDoc = name.startsWith("docs-") && isDocSlug(slug);
	if (
		!hasLocale(routing.locales, locale) ||
		(!isDoc && !seoPages.includes(name as SeoPage))
	)
		return new Response(null, { status: 404 });
	const [seo, hero, docs] = await Promise.all([
		getTranslations({ locale, namespace: "Seo" }),
		getTranslations({ locale, namespace: "Hero" }),
		getTranslations({ locale, namespace: "Nav" }),
	]);
	const labels = getDocLabels(locale);
	const app = withApp.includes(name);
	const title = isDoc
		? labels.titles[slug]
		: name === "home"
			? `${hero("titlePrimary")} ${hero("titleAccent")}`
			: seo(`${name as SeoPage}.title`);
	const body = isDoc
		? labels.descriptions[slug]
		: name === "home"
			? seo("home.title")
					.replace(/^LocDev[:：]\s*/, "")
					.replace(/^./, (letter) => letter.toUpperCase())
			: "";
	const [regular, bold, japanese, background, logo] = await Promise.all([
		asset("instrument-sans-450.ttf"),
		asset("instrument-sans-650.ttf"),
		asset("noto-sans-jp-700-subset.ttf"),
		picture(asset(app ? "app.png" : "plain.png")),
		picture(readFile(join(process.cwd(), "public", "logo.png"))),
	]);
	const size = title.length > 62 ? 56 : title.length > 34 ? 66 : 82;
	return new ImageResponse(
		<div
			style={{
				display: "flex",
				flexDirection: "column",
				width: "100%",
				height: "100%",
				padding: "58px 64px",
				backgroundImage: `url(${background})`,
				fontFamily: "Instrument Sans, Noto Sans JP",
				color: "#faf6f0",
			}}
		>
			<div style={{ display: "flex", alignItems: "center", gap: 16 }}>
				<img src={logo} alt="" width={52} height={52} />
				<span style={{ fontSize: 36, fontWeight: 700, letterSpacing: -2 }}>
					locdev<span style={{ color: "#ff8b4b" }}>.</span>
				</span>
				{isDoc && (
					<span style={{ fontSize: 28, color: "#b9b1a7", marginLeft: 8 }}>
						{docs("docs")}
					</span>
				)}
			</div>
			<div
				style={{
					display: "flex",
					flexDirection: "column",
					marginTop: app ? 74 : 92,
					width: app ? 590 : 1000,
				}}
			>
				<div
					style={{
						fontSize: app ? Math.min(size, 62) : size,
						fontWeight: 700,
						lineHeight: 1.08,
						letterSpacing: locale === "ja" ? -1 : -3,
					}}
				>
					{title}
				</div>
				{body && (
					<div
						style={{
							marginTop: 24,
							fontSize: 28,
							lineHeight: 1.4,
							fontWeight: 400,
							color: "#c9c1b6",
						}}
					>
						{body}
					</div>
				)}
			</div>
		</div>,
		{
			width: 1200,
			height: 630,
			fonts: [
				{ name: "Instrument Sans", data: regular, weight: 400 },
				{ name: "Instrument Sans", data: bold, weight: 700 },
				{ name: "Noto Sans JP", data: japanese, weight: 700 },
			],
		},
	);
}
