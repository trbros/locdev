import { ArrowRight } from "lucide-react";
import { getTranslations, setRequestLocale } from "next-intl/server";
import { DocsSearchButton } from "@/components/docs/docs-search-button";
import { DocsSidebar } from "@/components/docs/docs-sidebar";
import { Link } from "@/i18n/navigation";
import { docGroups } from "@/lib/docs";
import { getDocLabels } from "@/lib/docs-labels";
import { route } from "@/lib/routes.generated";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import "../../../styles/docs.css";

export const generateMetadata = pageMetadata("docs");

const paths = [
	{
		id: "first",
		slugs: ["installation", "getting-started", "app", "architecture"],
	},
	{ id: "stuck", slugs: ["doctor", "troubleshooting", "domains", "https"] },
] as const;

export default async function DocsIndex({ params }: LocaleParams) {
	const { locale } = await params;
	setRequestLocale(locale);
	const t = await getTranslations("Docs");
	const labels = getDocLabels(locale);
	const [start, ...groups] = docGroups;
	return (
		<div className="page-container docs-shell" data-index>
			<DocsSidebar locale={locale} />
			<div className="docs-index">
				<h1 className="display">{t("title")}</h1>
				<p className="lead">{t("body")}</p>
				<DocsSearchButton label={t("search")} />
				<div className="docs-paths">
					{paths.map(({ id, slugs }) => (
						<section key={id} aria-labelledby={`docs-${id}`}>
							<h2 className="sub-heading" id={`docs-${id}`}>
								{t(id)}
							</h2>
							<ul>
								{slugs.map((slug) => (
									<li key={slug}>
										<Link href={route("docs.$slug", { slug })}>
											{labels.titles[slug]}
											<ArrowRight size={16} aria-hidden="true" />
										</Link>
									</li>
								))}
							</ul>
						</section>
					))}
				</div>
				{[...groups, start].map((group) => (
					<section
						key={group.id}
						className="docs-group"
						aria-labelledby={`docs-group-${group.id}`}
					>
						<h2 className="sub-heading" id={`docs-group-${group.id}`}>
							{labels.groups[group.id]}
						</h2>
						<ul>
							{group.slugs.map((slug) => (
								<li key={slug}>
									<Link href={route("docs.$slug", { slug })}>
										<strong>{labels.titles[slug]}</strong>
										<span>{labels.descriptions[slug]}</span>
									</Link>
								</li>
							))}
						</ul>
					</section>
				))}
			</div>
		</div>
	);
}
