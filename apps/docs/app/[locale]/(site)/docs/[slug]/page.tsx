import {
	ArrowLeft,
	ArrowRight,
	ArrowUpRight,
	ChevronRight,
} from "lucide-react";
import { notFound } from "next/navigation";
import { getTranslations, setRequestLocale } from "next-intl/server";
import { DocArticle } from "@/components/docs/doc-article";
import { DocsSidebar } from "@/components/docs/docs-sidebar";
import { DocsToc } from "@/components/docs/docs-toc";
import { JsonLd } from "@/components/json-ld";
import { localeFileKey } from "@/i18n/locales";
import { Link } from "@/i18n/navigation";
import { routing } from "@/i18n/routing";
import { getDocHeadings } from "@/lib/doc-headings";
import { docGroups, docSlugs, getDoc, isDocSlug } from "@/lib/docs";
import { getDocLabels } from "@/lib/docs-labels";
import { repository } from "@/lib/repository";
import { route } from "@/lib/routes.generated";
import {
	absoluteUrl,
	breadcrumbs,
	buildMetadata,
	publisher,
	socialImage,
} from "@/lib/seo";
import "../../../../styles/docs.css";

type Params = { params: Promise<{ locale: string; slug: string }> };

export function generateStaticParams() {
	return routing.locales.flatMap((locale) =>
		docSlugs.map((slug) => ({ locale, slug })),
	);
}

export async function generateMetadata({ params }: Params) {
	const { locale, slug } = await params;
	if (!isDocSlug(slug)) notFound();
	const labels = getDocLabels(locale);
	return buildMetadata({
		locale,
		path: `/docs/${slug}`,
		title: labels.titles[slug],
		description: labels.descriptions[slug],
		image: `docs-${slug}`,
		type: "article",
		markdown: true,
	});
}

export default async function DocsDetail({ params }: Params) {
	const { locale, slug } = await params;
	if (!isDocSlug(slug)) notFound();
	setRequestLocale(locale);
	const t = await getTranslations("Docs");
	const labels = getDocLabels(locale);
	const content = await getDoc(locale, slug);
	const headings = getDocHeadings(content);
	const group = docGroups.find((item) =>
		(item.slugs as readonly string[]).includes(slug),
	);
	const index = docSlugs.indexOf(slug);
	const previous = docSlugs[index - 1];
	const next = docSlugs[index + 1];
	const file = `apps/docs/content/docs/${localeFileKey(locale)}/${slug}.md`;
	return (
		<div className="page-container docs-shell">
			<JsonLd
				graph={[
					{
						"@type": "TechArticle",
						headline: labels.titles[slug],
						description: labels.descriptions[slug],
						url: absoluteUrl(`/docs/${slug}`, locale),
						image: socialImage(locale, `docs-${slug}`),
						inLanguage: locale,
						author: publisher,
						publisher,
					},
					breadcrumbs(locale, [
						{ name: t("title"), path: "/docs" },
						{ name: labels.titles[slug], path: `/docs/${slug}` },
					]),
				]}
			/>
			<DocsSidebar locale={locale} slug={slug} />
			<div className="docs-main">
				<nav className="docs-breadcrumb" aria-label={t("breadcrumb")}>
					<Link href={route("docs")}>{t("title")}</Link>
					<ChevronRight size={14} aria-hidden="true" />
					{group && <span>{labels.groups[group.id]}</span>}
				</nav>
				{headings.length > 1 && (
					<details className="docs-toc-mobile">
						<summary>{t("toc")}</summary>
						<ul>
							{headings
								.filter((heading) => heading.level === 2)
								.map((heading) => (
									<li key={heading.id}>
										<a href={`#${heading.id}`}>{heading.title}</a>
									</li>
								))}
						</ul>
					</details>
				)}
				<DocArticle content={content} locale={locale} />
				<div className="docs-contribute">
					<a
						href={`${repository.url}/edit/main/${file}`}
						target="_blank"
						rel="noopener noreferrer"
					>
						{t("edit")}
						<ArrowUpRight size={15} aria-hidden="true" />
					</a>
					<a
						href={`${repository.issues}?${new URLSearchParams({ title: `Docs: ${slug} (${locale})` })}`}
						target="_blank"
						rel="noopener noreferrer"
					>
						{t("report")}
						<ArrowUpRight size={15} aria-hidden="true" />
					</a>
				</div>
				<nav className="docs-pager" aria-label={t("pager")}>
					{previous && (
						<Link href={route("docs.$slug", { slug: previous })} rel="prev">
							<ArrowLeft size={18} aria-hidden="true" />
							<span>
								<small>{labels.previous}</small>
								{labels.titles[previous]}
							</span>
						</Link>
					)}
					{next && (
						<Link href={route("docs.$slug", { slug: next })} rel="next">
							<span>
								<small>{labels.next}</small>
								{labels.titles[next]}
							</span>
							<ArrowRight size={18} aria-hidden="true" />
						</Link>
					)}
				</nav>
			</div>
			{headings.length > 1 && (
				<DocsToc
					key={`${locale}-${slug}`}
					headings={headings}
					label={t("toc")}
				/>
			)}
		</div>
	);
}
