import { ArrowRight } from "lucide-react";
import { getTranslations, setRequestLocale } from "next-intl/server";
import { ClientMessages } from "@/components/client-messages";
import { PageHead, PageNext } from "@/components/layout/page-parts";
import { SectionIndex } from "@/components/navigation/section-index";
import { InstallGuide } from "@/components/onboarding/install-guide";
import { Link } from "@/i18n/navigation";
import { getReleaseFeed } from "@/lib/github-releases";
import { selectRelease } from "@/lib/releases";
import { route } from "@/lib/routes.generated";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import "../../../styles/install.css";

export const revalidate = 900;
export const generateMetadata = pageMetadata("get-started");

export default async function GetStartedPage({ params }: LocaleParams) {
	setRequestLocale((await params).locale);
	const t = await getTranslations("Start");
	const feed = await getReleaseFeed();
	return (
		<>
			<PageHead title={t("title")} body={t("body")} />
			<div className="page-container guide-layout">
				<SectionIndex
					label={t("steps")}
					items={(["install", "check", "site", "https"] as const).map((id) => ({
						id,
						label: t(`${id}.title`),
					}))}
				/>
				<div className="guide">
					<ClientMessages namespaces={["Start"]}>
						<InstallGuide
							assets={selectRelease(feed.releases, "stable")?.assets ?? []}
						/>
					</ClientMessages>
				</div>
			</div>
			<PageNext title={t("nextTitle")} body={t("nextBody")}>
				<Link href={route("docs")} className="btn-ember">
					{t("docs")}
					<ArrowRight size={17} aria-hidden="true" />
				</Link>
			</PageNext>
		</>
	);
}
