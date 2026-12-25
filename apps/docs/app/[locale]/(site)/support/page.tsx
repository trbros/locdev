import { ArrowRight, ArrowUpRight } from "lucide-react";
import { getTranslations, setRequestLocale } from "next-intl/server";
import { PageHead } from "@/components/layout/page-parts";
import { CommandBlock } from "@/components/ui/command-block";
import { Link } from "@/i18n/navigation";
import { repository } from "@/lib/repository";
import { route } from "@/lib/routes.generated";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import { siteInformation } from "@/lib/site-information";
import "../../../styles/project.css";

export const generateMetadata = pageMetadata("support");

const doc = (slug: Parameters<typeof route<"docs.$slug">>[1]["slug"]) =>
	route("docs.$slug", { slug });
const topics = [
	{ key: "projects", href: doc("troubleshooting") },
	{ key: "domains", href: doc("domains") },
	{ key: "https", href: doc("https") },
	{ key: "runtime", href: doc("runtimes") },
	{ key: "installation", href: "/get-started" },
	{ key: "updates", href: doc("updating") },
] as const;
const report = `${repository.issues}?${new URLSearchParams({
	title: "Bug report",
	body: "## LocDev version\n\n## OS and architecture\n\n## Stack and command\n\n## Steps to reproduce\n\n## Expected behavior\n\n## Actual behavior\n\n## Redacted logs (no tokens, passwords or personal data)\n",
})}`;

export default async function SupportPage({ params }: LocaleParams) {
	setRequestLocale((await params).locale);
	const t = await getTranslations("Support");
	return (
		<>
			<PageHead
				title={t("title")}
				body={t("body")}
				aside={
					<div className="support-doctor">
						<h2 className="sub-heading">{t("quickCheck")}</h2>
						<p>{t("checkBody")}</p>
						<CommandBlock command={"locdev doctor"} />
						<Link href={doc("doctor")} className="text-link">
							{t("doctorGuide")}
							<ArrowRight size={15} aria-hidden="true" />
						</Link>
					</div>
				}
			/>
			<section className="page-container" aria-labelledby="support-topics">
				<h2 className="section-heading" id="support-topics">
					{t("topicsTitle")}
				</h2>
				<ul className="line-links">
					{topics.map(({ key, href }) => (
						<li key={key}>
							<Link href={href}>
								<strong>{t(`topics.${key}.title`)}</strong>
								<span>{t(`topics.${key}.body`)}</span>
								<ArrowRight size={19} aria-hidden="true" />
							</Link>
						</li>
					))}
				</ul>
				<p className="more-guides">
					{t("maintenanceTitle")}:{" "}
					<Link href={doc("troubleshooting")}>{t("troubleshooting")}</Link>
					<Link href={doc("uninstalling")}>{t("uninstalling")}</Link>
					<Link href="/changelog">{t("changelog")}</Link>
					<Link href="/faq">FAQ</Link>
				</p>
			</section>
			<section className="report" aria-labelledby="support-report">
				<div className="page-container">
					<div>
						<h2 className="section-heading" id="support-report">
							{t("reportTitle")}
						</h2>
						<p className="lead">{t("reportBody")}</p>
						<div className="actions">
							<a
								href={report}
								className="btn-ember"
								target="_blank"
								rel="noopener noreferrer"
							>
								{t("reportAction")}
								<ArrowUpRight size={16} aria-hidden="true" />
							</a>
							<a
								href={`${repository.url}/issues`}
								className="btn-outline"
								target="_blank"
								rel="noopener noreferrer"
							>
								{t("issues")}
							</a>
						</div>
						<p className="fine-print">{t("noSla")}</p>
					</div>
					<div>
						<h3 className="sub-heading">{t("beforeTitle")}</h3>
						<ol className="step-list">
							{(["step1", "step2", "step3", "step4"] as const).map((key) => (
								<li key={key}>{t(key)}</li>
							))}
						</ol>
						<CommandBlock
							command={"locdev --version\nlocdev status\nlocdev doctor"}
						/>
					</div>
				</div>
			</section>
			<section
				className="page-container aside-line"
				aria-labelledby="support-security"
			>
				<h2 className="sub-heading" id="support-security">
					{t("securityTitle")}
				</h2>
				<p>
					{siteInformation.securityContact
						? t("securityBody")
						: t("securityPending")}
				</p>
				{siteInformation.securityContact ? (
					<Link href="/security" className="text-link">
						{t("privateReport")}
						<ArrowRight size={15} aria-hidden="true" />
					</Link>
				) : (
					<Link href={doc("security")} className="text-link">
						{t("securityDocs")}
						<ArrowRight size={15} aria-hidden="true" />
					</Link>
				)}
			</section>
		</>
	);
}
