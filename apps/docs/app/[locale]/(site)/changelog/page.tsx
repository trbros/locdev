import { ArrowRight, ArrowUpRight, Download } from "lucide-react";
import {
	getFormatter,
	getTranslations,
	setRequestLocale,
} from "next-intl/server";
import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";
import { PageHead } from "@/components/layout/page-parts";
import { SectionIndex } from "@/components/navigation/section-index";
import { ScrollToHash } from "@/components/scroll-to-hash";
import { Link } from "@/i18n/navigation";
import { getChangelog } from "@/lib/changelog";
import { getReleaseFeed } from "@/lib/github-releases";
import { githubReleases } from "@/lib/repository";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import "../../../styles/changelog.css";

export const revalidate = 900;
export const generateMetadata = pageMetadata("changelog");

export default async function ChangelogPage({ params }: LocaleParams) {
	const { locale } = await params;
	setRequestLocale(locale);
	const t = await getTranslations("Changelog");
	const format = await getFormatter();
	const feed = await getReleaseFeed();
	const entries = await getChangelog(locale);
	const name = (version: string) =>
		version === "Unreleased" ? t("unreleased") : version;
	return (
		<>
			<PageHead
				title={t("title")}
				body={t("body")}
				actions={
					<a
						className="btn-outline"
						href={githubReleases}
						target="_blank"
						rel="noopener noreferrer"
					>
						{t("github")}
						<ArrowUpRight size={16} aria-hidden="true" />
					</a>
				}
			/>
			<div className="page-container changelog">
				<SectionIndex
					label={t("versions")}
					items={entries.map(({ version }) => ({
						id: `v${version}`,
						label: name(version),
					}))}
				/>
				<div>
					{entries.map((entry) => {
						const release = feed.releases.find(
							(item) => item.tag.replace(/^v/, "") === entry.version,
						);
						const day = /^\d{4}-\d{2}-\d{2}$/.test(entry.date ?? "")
							? new Date(`${entry.date}T12:00:00Z`)
							: null;
						return (
							<article key={entry.version} id={`v${entry.version}`}>
								<header>
									<h2 className="section-heading">{name(entry.version)}</h2>
									{entry.date && (
										<time
											dateTime={day ? (entry.date ?? undefined) : undefined}
										>
											{day
												? format.dateTime(day, {
														dateStyle: "long",
														timeZone: "UTC",
													})
												: entry.date}
										</time>
									)}
									{!entry.released && entry.version !== "Unreleased" && (
										<span>{t("notPublished")}</span>
									)}
								</header>
								<div className="prose">
									<ReactMarkdown
										remarkPlugins={[remarkGfm]}
										skipHtml
										components={{
											a: ({ children, href }) => (
												<a
													href={href}
													target="_blank"
													rel="noopener noreferrer"
												>
													{children}
												</a>
											),
										}}
									>
										{entry.body}
									</ReactMarkdown>
								</div>
								{release && (
									<p className="actions">
										{release === feed.releases[0] && (
											<Link href="/download" className="btn-ember small">
												<Download size={16} aria-hidden="true" />
												{t("files")}
											</Link>
										)}
										<a
											href={release.url}
											className="text-link"
											target="_blank"
											rel="noopener noreferrer"
										>
											{t("fullRelease")}
											<ArrowRight size={15} aria-hidden="true" />
										</a>
									</p>
								)}
							</article>
						);
					})}
					<p className="changelog-source">{t("source")}</p>
				</div>
			</div>
			<ScrollToHash />
		</>
	);
}
