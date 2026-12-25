import { getTranslations, setRequestLocale } from "next-intl/server";
import { Suspense } from "react";
import { ClientMessages } from "@/components/client-messages";
import { PageHead } from "@/components/layout/page-parts";
import {
	ProjectGenerator,
	ProjectGeneratorFromUrl,
} from "@/components/onboarding/project-generator";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import "../../../styles/install.css";

export const generateMetadata = pageMetadata("configure");

export default async function ConfigurePage({ params }: LocaleParams) {
	setRequestLocale((await params).locale);
	const t = await getTranslations("Generator");
	return (
		<>
			<PageHead title={t("title")} body={t("body")} />
			<div className="page-container">
				<ClientMessages namespaces={["Generator"]}>
					<Suspense fallback={<ProjectGenerator />}>
						<ProjectGeneratorFromUrl />
					</Suspense>
				</ClientMessages>
			</div>
		</>
	);
}
