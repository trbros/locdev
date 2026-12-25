import { ArrowRight, Download } from "lucide-react";
import { getTranslations, setRequestLocale } from "next-intl/server";
import { LogoMark } from "@/components/brand";
import { FeatureGroups } from "@/components/features/feature-groups";
import { PageHead, PageNext } from "@/components/layout/page-parts";
import { AppShot } from "@/components/showcase/app-shot";
import { Link } from "@/i18n/navigation";
import { route } from "@/lib/routes.generated";
import { type LocaleParams, pageMetadata } from "@/lib/seo";

export const generateMetadata = pageMetadata("features");

export default async function FeaturesPage({ params }: LocaleParams) {
	setRequestLocale((await params).locale);
	const t = await getTranslations("FeaturePage");
	return (
		<>
			<PageHead
				className="features-head"
				title={t("title")}
				body={t("body")}
				actions={
					<>
						<Link href="/download" className="btn-ember">
							<Download size={18} aria-hidden="true" />
							{t("primary")}
						</Link>
						<Link
							href={route("docs.$slug", { slug: "getting-started" })}
							className="btn-outline"
						>
							{t("secondary")}
						</Link>
					</>
				}
			/>
			<div className="page-container features-shot">
				<AppShot
					name="dashboard"
					alt={t("shotAlt")}
					sizes="(max-width: 1280px) 94vw, 1186px"
				/>
			</div>
			<FeatureGroups />
			<section className="rule-top architecture">
				<div className="page-container section-pad">
					<div>
						<h2 className="section-heading">{t("architecture.title")}</h2>
						<p className="lead">{t("architecture.body")}</p>
						<Link
							href={route("docs.$slug", { slug: "architecture" })}
							className="text-link"
						>
							{t("architecture.link")}
							<ArrowRight size={15} aria-hidden="true" />
						</Link>
					</div>
					<div className="architecture-map">
						<ul>
							<li>{t("architecture.app")}</li>
							<li>{t("architecture.cli")}</li>
						</ul>
						<p>
							<LogoMark size={26} />
							<code>locdevd</code>
						</p>
						<ul>
							{(["proxy", "dns", "sites", "services"] as const).map((id) => (
								<li key={id}>{t(`architecture.${id}`)}</li>
							))}
						</ul>
					</div>
				</div>
			</section>
			<section className="rule-top control">
				<div className="page-container section-pad">
					<h2 className="section-heading">{t("control.title")}</h2>
					<dl>
						{(["inspect", "undo", "secrets"] as const).map((id) => (
							<div key={id}>
								<dt>{t(`control.${id}`)}</dt>
								<dd>{t(`control.${id}Body`)}</dd>
							</div>
						))}
					</dl>
					<Link
						href={route("docs.$slug", { slug: "security" })}
						className="text-link"
					>
						{t("control.link")}
						<ArrowRight size={15} aria-hidden="true" />
					</Link>
				</div>
			</section>
			<PageNext title={t("next.title")} body={t("next.body")}>
				<Link
					href={route("docs.$slug", { slug: "getting-started" })}
					className="btn-ember"
				>
					{t("secondary")}
				</Link>
				<Link href="/stacks" className="btn-outline">
					Stacks
				</Link>
			</PageNext>
		</>
	);
}
