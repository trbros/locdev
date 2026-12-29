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
import "../../../styles/project.css";

export const generateMetadata = pageMetadata("terms");

/** Changes with the text of any section, in the four languages. */
const updated = "2026-12-29";

const sections = [
	"scope",
	"license",
	"mobile",
	"use",
	"third",
	"site",
	"brand",
	"price",
	"warranty",
	"changes",
	"law",
	"contact",
] as const;

const links: Partial<Record<(typeof sections)[number], string>> = {
	license: route("license"),
	use: route("docs.$slug", { slug: "security" }),
	site: route("privacy"),
	price: route("donate"),
	contact: route("contact"),
};

export default async function TermsPage({ params }: LocaleParams) {
	setRequestLocale((await params).locale);
	const [t, format] = await Promise.all([
		getTranslations("Terms"),
		getFormatter(),
	]);
	return (
		<>
			<PageHead title={t("title")} body={t("body")} />
			<div className="page-container indexed-page">
				<SectionIndex
					label={t("sections")}
					items={sections.map((key) => ({
						id: `terms-${key}`,
						label: t(`${key}Title`),
					}))}
				/>
				<article className="prose">
					{sections.map((key) => (
						<section key={key} id={`terms-${key}`}>
							<h2>{t(`${key}Title`)}</h2>
							<p>{t(`${key}Body`)}</p>
							{links[key] && (
								<Link href={links[key]} className="text-link">
									{t(`${key}Link` as "licenseLink")}
									<ArrowRight size={15} aria-hidden="true" />
								</Link>
							)}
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
