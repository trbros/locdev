import { ArrowUpRight } from "lucide-react";
import type { Metadata } from "next";
import { getTranslations, setRequestLocale } from "next-intl/server";
import { PageHead } from "@/components/layout/page-parts";
import { SectionIndex } from "@/components/navigation/section-index";
import { Link } from "@/i18n/navigation";
import { route } from "@/lib/routes.generated";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import { privacyConfirmed, siteInformation } from "@/lib/site-information";
import "../../../styles/project.css";

const metadata = pageMetadata("privacy");
export async function generateMetadata(props: LocaleParams): Promise<Metadata> {
	return {
		...(await metadata(props)),
		...(privacyConfirmed ? {} : { robots: { index: false, follow: true } }),
	};
}

const sections = [
	"browser",
	"generator",
	"external",
	"hosting",
	"app",
	"contact",
] as const;

export default async function PrivacyPage({ params }: LocaleParams) {
	setRequestLocale((await params).locale);
	const t = await getTranslations("Privacy");
	return (
		<>
			<PageHead title={t("title")} body={t("body")} />
			<div className="page-container indexed-page">
				<SectionIndex
					label={t("sections")}
					items={sections.map((key) => ({
						id: `privacy-${key}`,
						label: t(`${key}Title`),
					}))}
				/>
				<article className="prose">
					{!privacyConfirmed && <p className="notice-line">{t("pending")}</p>}
					{sections.map((key) => (
						<section key={key} id={`privacy-${key}`}>
							<h2>{t(`${key}Title`)}</h2>
							<p>{t(`${key}Body`)}</p>
							{key === "hosting" && (
								<>
									<dl className="fact-list">
										<div>
											<dt>{t("provider")}</dt>
											<dd>{siteInformation.hosting ?? t("unconfirmed")}</dd>
										</div>
										{siteInformation.retention && (
											<div>
												<dt>{t("retention")}</dt>
												<dd>{siteInformation.retention}</dd>
											</div>
										)}
									</dl>
									{!siteInformation.retention && <p>{t("retentionDefault")}</p>}
									<p className="link-row">
										<a
											href="https://vercel.com/docs/logs/runtime"
											target="_blank"
											rel="noopener noreferrer"
										>
											{t("hostingDocs")}
										</a>
										<a
											href="https://vercel.com/legal/privacy-notice"
											target="_blank"
											rel="noopener noreferrer"
										>
											{t("hostingPrivacy")}
										</a>
									</p>
								</>
							)}
							{key === "app" && (
								<p className="link-row">
									<Link href={route("docs.$slug", { slug: "security" })}>
										{t("appDocs")}
									</Link>
									<Link href={route("mobile-privacy")}>{t("mobileLink")}</Link>
								</p>
							)}
							{key === "contact" &&
								(siteInformation.privacyContact ? (
									<a
										className="btn-outline"
										href={siteInformation.privacyContact}
									>
										{t("contactAction", {
											contact: siteInformation.privacyContact.replace(
												/^mailto:/,
												"",
											),
										})}
										<ArrowUpRight size={16} aria-hidden="true" />
									</a>
								) : (
									<p className="notice-line">{t("contactPending")}</p>
								))}
						</section>
					))}
					<p className="fine-print">{t("changes")}</p>
				</article>
			</div>
		</>
	);
}
