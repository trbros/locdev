import { ArrowRight, Smartphone } from "lucide-react";
import { getTranslations } from "next-intl/server";
import { Link } from "@/i18n/navigation";

/** The phone app isn't in the store yet. Once it is, link to it or remove this. */
export async function MobileNotice() {
	const t = await getTranslations("MobileNotice");
	return (
		<aside className="mobile-notice" aria-label="LocDev Mobile">
			<Link href="/docs/mobile" className="page-container wide">
				<Smartphone size={16} aria-hidden="true" />
				<span>{t("text")}</span>
				<strong>
					{t("link")}
					<ArrowRight size={14} aria-hidden="true" />
				</strong>
			</Link>
		</aside>
	);
}
