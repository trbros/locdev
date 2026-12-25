import { ArrowUpRight, Download, Terminal } from "lucide-react";
import { getImageProps } from "next/image";
import { getLocale, getTranslations } from "next-intl/server";
import { WaveField } from "@/components/animations/wave-field";
import { AppShowcase, type ScreenId } from "@/components/showcase/app-showcase";
import type { Shot } from "@/components/showcase/zoomable-shot";
import { Link } from "@/i18n/navigation";
import { appVersion } from "@/lib/app-version";
import { shotUrl } from "@/lib/screenshots";

const files = {
	sites: "sites",
	runtimes: "runtimes",
	services: "services",
	database: "database",
	debug: "debug-center",
	mailbox: "mailbox",
	doctor: "doctor",
} satisfies Record<ScreenId, string>;

const shotSizes = "(max-width: 650px) 150vw, (max-width: 1240px) 90vw, 1066px";

export async function Hero() {
	const [t, s, locale] = await Promise.all([
		getTranslations("Hero"),
		getTranslations("Shots"),
		getLocale(),
	]);
	const shots = Object.fromEntries(
		(Object.keys(files) as ScreenId[]).map((id) => [
			id,
			{
				dark: shotUrl(locale, "dark", files[id]) ?? "",
				light: shotUrl(locale, "light", files[id]) ?? "",
				alt: `${s(`${id}.name`)}. ${s(`${id}.body`)}`,
			},
		]),
	) as Record<ScreenId, Shot>;
	return (
		<section className="hero">
			{/* The capture is the page's largest paint. Its theme is only known in
			    the browser, so each version is preloaded for its system theme. */}
			{(["dark", "light"] as const).map((theme) => {
				const { props } = getImageProps({
					src: shots.sites[theme],
					alt: "",
					width: 1920,
					height: 1200,
					sizes: shotSizes,
				});
				return (
					<link
						key={theme}
						rel="preload"
						as="image"
						href={props.src}
						imageSrcSet={props.srcSet}
						imageSizes={props.sizes}
						media={`(prefers-color-scheme: ${theme})`}
						fetchPriority="high"
					/>
				);
			})}
			<WaveField />
			<div className="hero-intro">
				<Link href="/changelog" className="kicker hero-kicker">
					<span className="led led-green" />
					{appVersion} · {t("kicker")}
					<ArrowUpRight size={14} aria-hidden="true" />
				</Link>
				<h1>
					{t("titlePrimary")} <span>{t("titleAccent")}</span>
				</h1>
				<p>{t.rich("body", { code: (chunks) => <code>{chunks}</code> })}</p>
				<div className="actions">
					<Link href="/download" className="btn-ember">
						<Download size={18} aria-hidden="true" />
						{t("primary")}
					</Link>
					<a href="#cli" className="btn-outline">
						<Terminal size={18} aria-hidden="true" />
						{t("secondary")}
					</a>
				</div>
				<div className="hero-hint">{t("hint")}</div>
			</div>
			<AppShowcase shots={shots} sizes={shotSizes} />
		</section>
	);
}
