import { ArrowRight, ArrowUpRight } from "lucide-react";
import { getTranslations, setRequestLocale } from "next-intl/server";
import { ClientMessages } from "@/components/client-messages";
import { PageHead, PageNext } from "@/components/layout/page-parts";
import { ServiceCatalog } from "@/components/services/service-catalog";
import { ServiceIcon } from "@/components/services/service-icon";
import { AppShot } from "@/components/showcase/app-shot";
import { Link } from "@/i18n/navigation";
import { route } from "@/lib/routes.generated";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import {
	locdevSupport,
	serviceRequestUrl,
	services,
} from "@/lib/stack-services";
import "../../../styles/catalog.css";

export const generateMetadata = pageMetadata("services");

export default async function ServicesPage({ params }: LocaleParams) {
	setRequestLocale((await params).locale);
	const t = await getTranslations("Services");
	const engines = services.filter(
		(service) => locdevSupport(service.id) === "instances",
	);
	return (
		<ClientMessages namespaces={["Services"]}>
			<PageHead title={t("title")} body={t("body")} />
			<section className="page-container engines">
				<AppShot
					name="services"
					alt={t("enginesAlt")}
					sizes="(max-width: 960px) 92vw, 720px"
				/>
				<div>
					<h2 className="section-heading">{t("enginesTitle")}</h2>
					<p>{t("enginesBody")}</p>
					<ul>
						{engines.map((service) => (
							<li key={service.id}>
								<ServiceIcon service={service} />
								{service.name}
							</li>
						))}
					</ul>
					<Link
						href={route("docs.$slug", { slug: "services" })}
						className="text-link"
					>
						{t("guide")}
						<ArrowRight size={15} aria-hidden="true" />
					</Link>
				</div>
			</section>
			<div className="page-container service-section">
				<ServiceCatalog />
			</div>
			<PageNext title={t("nextTitle")} body={t("nextBody")}>
				<a
					className="btn-ember"
					href={serviceRequestUrl("LocDev")}
					target="_blank"
					rel="noopener noreferrer"
				>
					{t("request")}
					<ArrowUpRight size={17} aria-hidden="true" />
				</a>
			</PageNext>
		</ClientMessages>
	);
}
