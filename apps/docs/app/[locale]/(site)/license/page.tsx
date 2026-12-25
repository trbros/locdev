import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { ArrowDownToLine, ArrowUpRight } from "lucide-react";
import { getTranslations, setRequestLocale } from "next-intl/server";
import { ClientMessages } from "@/components/client-messages";
import { PageHead } from "@/components/layout/page-parts";
import { LicenseReader } from "@/components/license/license-reader";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import "../../../styles/project.css";

export const generateMetadata = pageMetadata("license");

export default async function LicensePage({ params }: LocaleParams) {
	setRequestLocale((await params).locale);
	const t = await getTranslations("License");
	const text = await readFile(
		join(process.cwd(), "public/licenses/Apache-2.0.txt"),
		"utf8",
	);
	return (
		<>
			<PageHead
				title={t("title")}
				body={t("body")}
				actions={
					<>
						<a
							href="/licenses/Apache-2.0.txt"
							download="Apache-2.0.txt"
							className="btn-ember"
						>
							<ArrowDownToLine size={17} aria-hidden="true" />
							{t("download")}
						</a>
						<a
							href="https://www.apache.org/licenses/LICENSE-2.0"
							target="_blank"
							rel="noopener noreferrer"
							className="btn-outline"
						>
							{t("official")}
							<ArrowUpRight size={16} aria-hidden="true" />
						</a>
					</>
				}
			/>
			<div className="page-container license-summary">
				<section data-tone="can">
					<h2 className="sub-heading">{t("permissionsTitle")}</h2>
					<dl>
						{(["use", "modify", "share"] as const).map((key) => (
							<div key={key}>
								<dt>{t(`${key}Title`)}</dt>
								<dd>{t(`${key}Body`)}</dd>
							</div>
						))}
					</dl>
				</section>
				<section data-tone="must">
					<h2 className="sub-heading">{t("conditionsTitle")}</h2>
					<ul>
						{(["condition1", "condition2", "condition3"] as const).map(
							(key) => (
								<li key={key}>{t(key)}</li>
							),
						)}
					</ul>
				</section>
				<section data-tone="not">
					<h2 className="sub-heading">{t("limitsTitle")}</h2>
					<p>{t("limitsBody")}</p>
					<p>{t("dependencies")}</p>
				</section>
			</div>
			<section
				className="page-container license-text"
				aria-labelledby="license-full"
			>
				<h2 className="section-heading" id="license-full">
					{t("fullTitle")}
				</h2>
				<p className="lead">{t("fullBody")}</p>
				<ClientMessages namespaces={["LicenseReader"]}>
					<LicenseReader text={text} />
				</ClientMessages>
			</section>
		</>
	);
}
