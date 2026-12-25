import { ArrowRight, ArrowUpRight } from "lucide-react";
import { getTranslations, setRequestLocale } from "next-intl/server";
import { PageHead, PageNext } from "@/components/layout/page-parts";
import { Link } from "@/i18n/navigation";
import { sponsors } from "@/lib/project";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import "../../../styles/project.css";

export const generateMetadata = pageMetadata("donate");

export default async function DonatePage({ params }: LocaleParams) {
	setRequestLocale((await params).locale);
	const t = await getTranslations("Donate");
	return (
		<>
			<PageHead title={t("title")} body={t("body")} />
			<div className="page-container">
				<ul className="donate-ways">
					{(["sponsors", "coffee"] as const).map((key) => (
						<li key={key}>
							<a
								href={key === "sponsors" ? sponsors.github : sponsors.coffee}
								target="_blank"
								rel="noopener noreferrer"
							>
								<strong>{t(`${key}Title`)}</strong>
								<span>{t(`${key}Body`)}</span>
								<ArrowUpRight size={24} aria-hidden="true" />
							</a>
						</li>
					))}
				</ul>
				<p className="fine-print">{t("noPayment")}</p>
			</div>
			<section
				className="page-container split"
				aria-labelledby="donate-priorities"
			>
				<div>
					<h2 className="section-heading" id="donate-priorities">
						{t("prioritiesTitle")}
					</h2>
					<div className="head-note">
						<h3>{t("termsTitle")}</h3>
						<p>{t("terms")}</p>
						<Link href="/license" className="text-link">
							{t("licenseLink")}
							<ArrowRight size={15} aria-hidden="true" />
						</Link>
					</div>
				</div>
				<dl className="definition-list">
					{(["maintenance", "runtimes", "releases", "experience"] as const).map(
						(key) => (
							<div key={key}>
								<dt>{t(`${key}Title`)}</dt>
								<dd>{t(`${key}Body`)}</dd>
							</div>
						),
					)}
				</dl>
			</section>
			<PageNext title={t("otherTitle")} body={t("otherBody")}>
				<Link href="/contribute" className="btn-outline">
					{t("contribute")}
					<ArrowRight size={16} aria-hidden="true" />
				</Link>
			</PageNext>
		</>
	);
}
