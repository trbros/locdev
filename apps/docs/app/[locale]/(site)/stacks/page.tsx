import { ArrowUpRight } from "lucide-react";
import { getTranslations, setRequestLocale } from "next-intl/server";
import { Suspense } from "react";
import { ClientMessages } from "@/components/client-messages";
import { PageHead, PageNext } from "@/components/layout/page-parts";
import {
	StackCatalog,
	StackCatalogView,
} from "@/components/stacks/stack-catalog";
import { Link } from "@/i18n/navigation";
import { appFacts } from "@/lib/app-facts";
import { route } from "@/lib/routes.generated";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import { frameworkRequestUrl, stacks } from "@/lib/stacks";
import "../../../styles/catalog.css";

export const generateMetadata = pageMetadata("stacks");

export default async function StacksPage({ params }: LocaleParams) {
	setRequestLocale((await params).locale);
	const t = await getTranslations("Stacks");
	return (
		<>
			<PageHead
				title={t("pageTitle")}
				body={t("pageBody")}
				aside={
					<p className="head-note">
						{t("factBody", {
							count: appFacts.frameworks,
							starters: appFacts.starters,
							shown: stacks.length,
						})}
					</p>
				}
			/>
			<div className="page-container">
				{/* The fallback is the whole list, so it's in the page's HTML. */}
				<ClientMessages namespaces={["Stacks"]}>
					<Suspense fallback={<StackCatalogView search="" />}>
						<StackCatalog />
					</Suspense>
				</ClientMessages>
			</div>
			<PageNext title={t("requestTitle")} body={t("requestBody")}>
				<a
					className="btn-ember"
					href={frameworkRequestUrl()}
					target="_blank"
					rel="noopener noreferrer"
				>
					{t("request")}
					<ArrowUpRight size={17} aria-hidden="true" />
				</a>
				<Link
					className="btn-outline"
					href={route("docs.$slug", { slug: "sites" })}
				>
					{t("setup")}
				</Link>
			</PageNext>
		</>
	);
}
