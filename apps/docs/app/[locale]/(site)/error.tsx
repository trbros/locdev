"use client";

import { useTranslations } from "next-intl";
import { Link } from "@/i18n/navigation";

export default function PageError({
	retry,
}: {
	error: unknown;
	retry: () => void;
}) {
	const t = useTranslations("PageError");
	return (
		<section className="page-container page-error" role="alert">
			<h1 className="section-heading">{t("title")}</h1>
			<p className="lead">{t("body")}</p>
			<div className="actions">
				<button type="button" className="btn-ember" onClick={retry}>
					{t("retry")}
				</button>
				<Link href="/" className="btn-outline">
					{t("home")}
				</Link>
			</div>
		</section>
	);
}
