import { ArrowRight } from "lucide-react";
import { getTranslations } from "next-intl/server";
import { Link } from "@/i18n/navigation";
import { appFacts } from "@/lib/app-facts";
import { cliSamples, cliSampleVersion } from "@/lib/cli-samples";
import { route } from "@/lib/routes.generated";
import { CliTabs } from "./cli-tabs";
import { TuiDemo } from "./tui-demo";

export async function CliSection() {
	const t = await getTranslations("Home.cli");
	return (
		<section className="cli-section rule-top" id="cli">
			<div className="page-container section-pad cli-grid">
				<div className="cli-copy">
					<h2 className="section-heading">{t("title")}</h2>
					<p className="lead">
						{t.rich("body", {
							count: appFacts.commands,
							code: (chunks) => <code>{chunks}</code>,
						})}
					</p>
					<Link
						href={route("docs.$slug", { slug: "cli" })}
						className="text-link"
					>
						{t("docs")}
						<ArrowRight size={15} aria-hidden="true" />
					</Link>
				</div>
				<CliTabs
					samples={cliSamples}
					note={t("note", { version: cliSampleVersion })}
					tui={<TuiDemo />}
				/>
			</div>
		</section>
	);
}
