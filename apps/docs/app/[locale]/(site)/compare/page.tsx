import { ArrowRight, ArrowUpRight } from "lucide-react";
import {
	getFormatter,
	getTranslations,
	setRequestLocale,
} from "next-intl/server";
import { Suspense } from "react";
import { ClientMessages } from "@/components/client-messages";
import {
	ComparisonTable,
	ComparisonView,
} from "@/components/comparison/comparison-table";
import { PageHead, PageNext } from "@/components/layout/page-parts";
import { Link } from "@/i18n/navigation";
import { reviewedOn } from "@/lib/comparison-matrix";
import { repository } from "@/lib/repository";
import { route } from "@/lib/routes.generated";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import "../../../styles/compare.css";

export const generateMetadata = pageMetadata("compare");

export default async function ComparePage({ params }: LocaleParams) {
	setRequestLocale((await params).locale);
	const t = await getTranslations("ComparisonMatrix");
	const format = await getFormatter();
	return (
		<>
			<PageHead title={t("experience.title")} body={t("experience.intro")} />
			<div className="page-container">
				<ClientMessages namespaces={["ComparisonMatrix"]}>
					<Suspense fallback={<ComparisonView search="" />}>
						<ComparisonTable />
					</Suspense>
				</ClientMessages>
			</div>
			<section className="section-pad compare-why">
				<div className="page-container">
					<h2 className="section-heading">{t("why.title")}</h2>
					<dl>
						{["native", "git", "email", "debug"].map((id) => (
							<div key={id}>
								<dt>{t(`why.${id}Title`)}</dt>
								<dd>{t(`why.${id}Body`)}</dd>
							</div>
						))}
					</dl>
				</div>
			</section>
			<section className="page-container compare-method">
				<h2 className="section-heading">{t("page.fairTitle")}</h2>
				<div>
					<p>{t("ui.disclaimer")}</p>
					<p>{t("page.fairDetails")}</p>
					<h3 className="sub-heading">{t("why.limitsTitle")}</h3>
					<p>{t("why.limitsBody")}</p>
					<h3 className="sub-heading">{t("page.correctionTitle")}</h3>
					<p>
						{t("page.correctionBody", {
							date: format.dateTime(new Date(`${reviewedOn}T12:00:00Z`), {
								dateStyle: "long",
								timeZone: "UTC",
							}),
						})}
					</p>
					<a
						className="text-link"
						href={`${repository.url}/issues/new`}
						target="_blank"
						rel="noopener noreferrer"
					>
						{t("page.correctionAction")}
						<ArrowUpRight size={15} aria-hidden="true" />
					</a>
				</div>
			</section>
			<PageNext title={t("experience.ctaTitle")} body={t("experience.ctaBody")}>
				<Link className="btn-ember" href="/download">
					{t("experience.downloadAction")}
					<ArrowRight size={17} aria-hidden="true" />
				</Link>
				<Link className="btn-outline" href={route("docs")}>
					{t("page.docsAction")}
				</Link>
			</PageNext>
		</>
	);
}
