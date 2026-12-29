import { ArrowRight } from "lucide-react";
import {
	getFormatter,
	getTranslations,
	setRequestLocale,
} from "next-intl/server";
import { PageHead } from "@/components/layout/page-parts";
import { SectionIndex } from "@/components/navigation/section-index";
import { Link } from "@/i18n/navigation";
import { route } from "@/lib/routes.generated";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import { siteInformation } from "@/lib/site-information";
import "../../../styles/project.css";

/** The policy the app stores ask for: this address is in their listings. */
export const generateMetadata = pageMetadata("mobile-privacy");

/** Changes with the text of any section, in the four languages. */
const updated = "2026-12-29";

const sections = [
	"summary",
	"phone",
	"computer",
	"camera",
	"lock",
	"google",
	"external",
	"store",
	"erase",
	"children",
	"changes",
	"contact",
] as const;

export default async function MobilePrivacyPage({ params }: LocaleParams) {
	setRequestLocale((await params).locale);
	const [t, format] = await Promise.all([
		getTranslations("MobilePrivacy"),
		getFormatter(),
	]);
	const email = siteInformation.privacyContact;
	return (
		<>
			<PageHead title={t("title")} body={t("body")} />
			<div className="page-container indexed-page">
				<SectionIndex
					label={t("sections")}
					items={sections.map((key) => ({
						id: `mobile-privacy-${key}`,
						label: t(`${key}Title`),
					}))}
				/>
				<article className="prose">
					{sections.map((key) => (
						<section key={key} id={`mobile-privacy-${key}`}>
							<h2>{t(`${key}Title`)}</h2>
							<p>{t(`${key}Body`)}</p>
							{key === "google" && (
								<p className="link-row">
									<a
										href="https://developers.google.com/ml-kit/android-data-disclosure"
										target="_blank"
										rel="noopener noreferrer"
									>
										{t("googleLink")}
									</a>
									<a
										href="https://policies.google.com/privacy"
										target="_blank"
										rel="noopener noreferrer"
									>
										{t("googlePolicy")}
									</a>
								</p>
							)}
							{key === "contact" &&
								(email ? (
									<a className="btn-outline" href={email}>
										{email.replace(/^mailto:/, "")}
									</a>
								) : (
									<Link href={route("contact")} className="text-link">
										{t("contactAction")}
										<ArrowRight size={15} aria-hidden="true" />
									</Link>
								))}
						</section>
					))}
					<p className="fine-print">
						{t("updated", {
							date: format.dateTime(new Date(`${updated}T12:00:00Z`), {
								dateStyle: "long",
								timeZone: "UTC",
							}),
						})}
					</p>
				</article>
			</div>
		</>
	);
}
