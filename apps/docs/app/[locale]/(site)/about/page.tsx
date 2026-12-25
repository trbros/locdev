import { ArrowRight, ArrowUpRight } from "lucide-react";
import { getTranslations, setRequestLocale } from "next-intl/server";
import { ClientMessages } from "@/components/client-messages";
import { FAQAnswer } from "@/components/faq/faq-answer";
import { PageHead, PageNext } from "@/components/layout/page-parts";
import { PackageList } from "@/components/project/package-list";
import { TrioooLogo } from "@/components/triooo-logo";
import { Link } from "@/i18n/navigation";
import { appVersion } from "@/lib/app-version";
import packages from "@/lib/generated/app-third-party.json";
import { repository } from "@/lib/repository";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import "../../../styles/project.css";

export const generateMetadata = pageMetadata("about");

export default async function AboutPage({ params }: LocaleParams) {
	setRequestLocale((await params).locale);
	const t = await getTranslations("About");
	const facts = [
		["version", appVersion.replace(/^v/, "")],
		["systems", "Linux, macOS, Windows"],
		["license", "Apache-2.0"],
		["languages", "Português, English, Español, 日本語"],
	] as const;
	return (
		<>
			<PageHead title={t("title")} body={t("body")} />
			<div className="page-container about-story">
				<section aria-labelledby="about-how">
					<h2 className="section-heading" id="about-how">
						{t("howTitle")}
					</h2>
					<FAQAnswer value={{ p1: t("how1"), p2: t("how2"), p3: t("how3") }} />
				</section>
				<aside aria-labelledby="about-facts">
					<h2 className="sub-heading" id="about-facts">
						{t("factsTitle")}
					</h2>
					<dl className="fact-list">
						{facts.map(([key, value]) => (
							<div key={key}>
								<dt>{t(key)}</dt>
								<dd>{value}</dd>
							</div>
						))}
					</dl>
					<Link href="/changelog" className="text-link">
						{t("history")}
						<ArrowRight size={15} aria-hidden="true" />
					</Link>
				</aside>
			</div>
			<section className="made-by">
				<div className="page-container">
					<h2>
						<span>{t("madeBy")}</span>
						<TrioooLogo role="img" aria-label="triooo" />
					</h2>
					<div>
						<p className="lead">{t("madeByBody")}</p>
						<a
							href="https://triooo.com.br"
							className="text-link"
							target="_blank"
							rel="noopener noreferrer"
						>
							{t("site")}
							<ArrowUpRight size={15} aria-hidden="true" />
						</a>
					</div>
				</div>
			</section>
			<section
				className="page-container packages"
				aria-labelledby="about-packages"
			>
				<div>
					<h2 className="section-heading" id="about-packages">
						{t("thirdParty")}
					</h2>
					<p className="lead">{t("packagesBody")}</p>
				</div>
				<div>
					<ClientMessages namespaces={["About"]}>
						<PackageList
							kind="rust"
							title={t("rust", { count: packages.rust.length })}
						/>
						<PackageList
							kind="npm"
							title={t("npm", { count: packages.npm.length })}
						/>
					</ClientMessages>
				</div>
			</section>
			<PageNext title={t("nextTitle")} body={t("nextBody")}>
				<Link href="/contribute" className="btn-ember">
					{t("contribute")}
				</Link>
				<a
					href={repository.url}
					className="btn-outline"
					target="_blank"
					rel="noopener noreferrer"
				>
					{t("repository")}
					<ArrowUpRight size={16} aria-hidden="true" />
				</a>
			</PageNext>
		</>
	);
}
