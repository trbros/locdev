import { ArrowRight } from "lucide-react";
import {
	getFormatter,
	getTranslations,
	setRequestLocale,
} from "next-intl/server";
import { ClientMessages } from "@/components/client-messages";
import { CodeBlock } from "@/components/docs/code-block";
import { HighlightedCode } from "@/components/docs/highlighted-code";
import { PageHead, PageNext } from "@/components/layout/page-parts";
import { DownloadPicker } from "@/components/releases/download-picker";
import { Link } from "@/i18n/navigation";
import { getReleaseFeed } from "@/lib/github-releases";
import {
	cliInstallCommands,
	sourceInstallCommands,
} from "@/lib/install-commands";
import { selectRelease } from "@/lib/releases";
import { route } from "@/lib/routes.generated";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import "../../../styles/install.css";

export const revalidate = 900;
export const generateMetadata = pageMetadata("download");

export default async function DownloadPage({ params }: LocaleParams) {
	setRequestLocale((await params).locale);
	const t = await getTranslations("Download");
	const format = await getFormatter();
	const feed = await getReleaseFeed();
	const release =
		selectRelease(feed.releases, "stable") ??
		selectRelease(feed.releases, "preview");
	const source = sourceInstallCommands("linux", "desktop");
	return (
		<>
			<PageHead
				title={t("title")}
				body={t("body")}
				aside={
					release && (
						<div className="release-now">
							<span>{t("latest")}</span>
							<strong>{release.tag.replace(/^v/, "")}</strong>
							<p>
								{t("published", {
									date: format.dateTime(new Date(release.publishedAt), {
										dateStyle: "long",
										timeZone: "UTC",
									}),
								})}
							</p>
							<Link href="/changelog" className="text-link">
								{t("notes")}
								<ArrowRight size={15} aria-hidden="true" />
							</Link>
						</div>
					)
				}
			/>
			<div className="page-container">
				<ClientMessages namespaces={["Download"]}>
					<DownloadPicker
						assets={release?.assets ?? []}
						commands={{
							windows: cliInstallCommands("windows").code,
							macos: cliInstallCommands("macos").code,
							linux: cliInstallCommands("linux").code,
						}}
					/>
				</ClientMessages>
				<section className="from-source">
					<div>
						<h2 className="section-heading">{t("sourceTitle")}</h2>
						<p>{t("sourceBody")}</p>
						<Link
							href={route("docs.$slug", { slug: "installation" })}
							className="text-link"
						>
							{t("sourceLink")}
							<ArrowRight size={15} aria-hidden="true" />
						</Link>
					</div>
					<CodeBlock code={source.code} language={source.language}>
						<HighlightedCode code={source.code} language={source.language} />
					</CodeBlock>
				</section>
			</div>
			<PageNext title={t("nextTitle")} body={t("nextBody")}>
				<Link href="/get-started" className="btn-ember">
					{t("nextAction")}
					<ArrowRight size={17} aria-hidden="true" />
				</Link>
			</PageNext>
		</>
	);
}
