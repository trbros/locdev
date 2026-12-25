import { Download } from "lucide-react";
import { getTranslations } from "next-intl/server";
import { WaveField } from "@/components/animations/wave-field";
import { GitHub } from "@/components/system-icons";
import { Link } from "@/i18n/navigation";
import { githubRepo } from "@/lib/repository";
import { route } from "@/lib/routes.generated";

export async function FinalCta() {
	const [t, h] = await Promise.all([
		getTranslations("Home.cta"),
		getTranslations("Hero"),
	]);
	return (
		<section className="final-cta rule-top">
			<WaveField sparks={14} />
			<h2 className="display" data-wave-anchor>
				{t("title")}
			</h2>
			<p className="lead">{t("body")}</p>
			<div className="actions">
				<Link href="/download" className="btn-ember">
					<Download size={18} aria-hidden="true" />
					{h("primary")}
				</Link>
				<Link href={route("docs")} className="btn-outline">
					{t("docs")}
				</Link>
				<a
					href={githubRepo}
					target="_blank"
					rel="noopener noreferrer"
					className="btn-outline"
				>
					<GitHub className="size-[18px]" aria-hidden="true" />
					GitHub
				</a>
			</div>
		</section>
	);
}
