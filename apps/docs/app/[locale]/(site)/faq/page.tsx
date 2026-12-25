import { ArrowRight } from "lucide-react";
import { getTranslations, setRequestLocale } from "next-intl/server";
import { ClientMessages } from "@/components/client-messages";
import { FaqBrowser } from "@/components/faq/faq-browser";
import { JsonLd } from "@/components/json-ld";
import { PageHead, PageNext } from "@/components/layout/page-parts";
import { Link } from "@/i18n/navigation";
import { getMainFaq } from "@/lib/faq";
import { route } from "@/lib/routes.generated";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import { faqGraph } from "@/lib/structured-data";
import "../../../styles/project.css";

export const generateMetadata = pageMetadata("faq");

const daily = [
	{ id: "services", href: "/services" },
	{ id: "offline", href: route("docs.$slug", { slug: "architecture" }) },
	{ id: "updates", href: route("docs.$slug", { slug: "updating" }) },
	{ id: "help", href: route("docs.$slug", { slug: "troubleshooting" }) },
] as const;

export default async function FaqPage({ params }: LocaleParams) {
	setRequestLocale((await params).locale);
	const t = await getTranslations("FaqPage");
	const groups = [
		{ id: "basics", title: t("basics"), entries: await getMainFaq() },
		{
			id: "daily",
			title: t("daily"),
			entries: daily.map(({ id, href }) => ({
				id,
				question: t(`${id}Question`),
				answer: t.raw(`${id}Answer`) as unknown,
				link: { href, label: t(`${id}Action`) },
			})),
		},
	];
	return (
		<>
			<JsonLd graph={[faqGraph(groups.flatMap(({ entries }) => entries))]} />
			<PageHead title={t("title")} body={t("body")} />
			<ClientMessages namespaces={["FaqPage", "Docs"]}>
				<FaqBrowser groups={groups} />
			</ClientMessages>
			<PageNext title={t("supportTitle")} body={t("supportBody")}>
				<Link href="/support" className="btn-outline">
					{t("supportAction")}
					<ArrowRight size={16} aria-hidden="true" />
				</Link>
			</PageNext>
		</>
	);
}
