// A client component: this boundary renders before the page sets its locale, and
// reading it from the request would make every page dynamic.
"use client";

import { useTranslations } from "next-intl";
import { WaveField } from "@/components/animations/wave-field";
import { MissingRequest } from "@/components/layout/missing-request";
import { Link } from "@/i18n/navigation";
import { route } from "@/lib/routes.generated";
import "../../styles/project.css";

export default function NotFound() {
	const t = useTranslations("NotFound");
	return (
		<section className="missing">
			<WaveField />
			<div className="page-container">
				<MissingRequest />
				<h1 className="display">{t("title")}</h1>
				<p className="lead">{t("body")}</p>
				<div className="actions">
					<Link href="/" className="btn-ember">
						{t("home")}
					</Link>
					<Link href={route("docs")} className="btn-outline">
						{t("docs")}
					</Link>
					<Link href="/support" className="btn-outline">
						{t("support")}
					</Link>
				</div>
			</div>
		</section>
	);
}
