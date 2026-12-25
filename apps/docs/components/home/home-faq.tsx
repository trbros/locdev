import { ArrowRight } from "lucide-react";
import { getTranslations } from "next-intl/server";
import { FaqList } from "@/components/faq/faq-list";
import { Link } from "@/i18n/navigation";
import { getMainFaq } from "@/lib/faq";

export async function HomeFaq() {
	const [t, entries] = await Promise.all([
		getTranslations("Home.faq"),
		getMainFaq(),
	]);
	return (
		<section className="rule-top">
			<div className="page-container section-pad home-faq">
				<div>
					<h2 className="section-heading">{t("title")}</h2>
					<Link href="/faq" className="text-link">
						{t("all")}
						<ArrowRight size={15} aria-hidden="true" />
					</Link>
				</div>
				<FaqList entries={entries} />
			</div>
		</section>
	);
}
