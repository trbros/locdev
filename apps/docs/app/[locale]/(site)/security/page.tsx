import { ArrowRight, Mail } from "lucide-react";
import type { Metadata } from "next";
import { notFound } from "next/navigation";
import { getTranslations, setRequestLocale } from "next-intl/server";
import { PageHead } from "@/components/layout/page-parts";
import { CopyButton } from "@/components/ui/copy-button";
import { Link } from "@/i18n/navigation";
import { route } from "@/lib/routes.generated";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import { siteInformation } from "@/lib/site-information";
import "../../../styles/project.css";

const metadata = pageMetadata("security");
export async function generateMetadata(props: LocaleParams): Promise<Metadata> {
	return {
		...(await metadata(props)),
		...(siteInformation.securityContact
			? {}
			: { robots: { index: false, follow: false } }),
	};
}

export default async function SecurityPage({ params }: LocaleParams) {
	setRequestLocale((await params).locale);
	if (!siteInformation.securityContact) notFound();
	const t = await getTranslations("SecurityReporting");
	const contact = siteInformation.securityContact.replace(/^mailto:/, "");
	return (
		<>
			<PageHead title={t("title")} body={t("body")} />
			<div className="page-container">
				<div className="security-contact">
					<a href={siteInformation.securityContact}>
						<Mail size={26} aria-hidden="true" />
						<span>{contact}</span>
					</a>
					<CopyButton value={contact} />
				</div>
				<p className="notice-line security-warning">{t("privateWarning")}</p>
			</div>
			<section
				className="page-container split"
				aria-labelledby="security-include"
			>
				<div>
					<h2 className="section-heading" id="security-include">
						{t("includeTitle")}
					</h2>
					<p className="lead">{t("prepareBody")}</p>
				</div>
				<dl className="definition-list">
					{([1, 2, 3] as const).map((step) => (
						<div key={step}>
							<dt>{t(`stepTitle${step}`)}</dt>
							<dd>{t(`step${step}`)}</dd>
						</div>
					))}
				</dl>
			</section>
			<div className="page-container two-notes">
				<section>
					<h2 className="sub-heading">{t("processTitle")}</h2>
					<p>{t("process")}</p>
				</section>
				<section>
					<h2 className="sub-heading">{t("limitsTitle")}</h2>
					<p>{t("limits")}</p>
				</section>
			</div>
			<nav
				className="page-container link-line"
				aria-label={t("resourcesTitle")}
			>
				<h2 className="sub-heading">{t("resourcesTitle")}</h2>
				<Link
					href={route("docs.$slug", { slug: "security" })}
					className="text-link"
				>
					{t("docs")}
					<ArrowRight size={15} aria-hidden="true" />
				</Link>
				<Link
					href={route("docs.$slug", { slug: "https" })}
					className="text-link"
				>
					HTTPS
					<ArrowRight size={15} aria-hidden="true" />
				</Link>
				<Link href="/support" className="text-link">
					{t("supportAction")}
					<ArrowRight size={15} aria-hidden="true" />
				</Link>
			</nav>
		</>
	);
}
