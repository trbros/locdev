import { getLocale, getTranslations } from "next-intl/server";
import { SectionIndex } from "@/components/navigation/section-index";
import { AppShot } from "@/components/showcase/app-shot";
import { Link } from "@/i18n/navigation";
import { type DocSlug, getDocLabels } from "@/lib/docs-labels";
import { route } from "@/lib/routes.generated";

const groups = [
	{
		id: "address",
		shot: "tunnels",
		docs: ["domains", "https", "subdomains", "tunnels", "metrics"],
	},
	{
		id: "run",
		shot: "new-project",
		docs: [
			"sites",
			"new-project",
			"parked-folders",
			"servers",
			"frameworks",
			"service",
		],
	},
	{
		id: "versions",
		shot: "runtimes-node",
		docs: ["runtimes", "php-settings", "environment", "dependencies"],
	},
	{
		id: "data",
		shot: "email-studio",
		docs: ["services", "database", "mailbox", "email-studio"],
	},
	{
		id: "debug",
		shot: "debug-problems",
		docs: ["debug-center", "doctor", "tinker", "troubleshooting"],
	},
	{
		id: "ship",
		shot: "git",
		docs: ["git", "deploy", "actions", "config-files", "editors"],
	},
] as const satisfies readonly {
	id: string;
	shot: string;
	docs: readonly DocSlug[];
}[];

/** Every feature the docs cover, by what it's for. Names and one-line
 *  descriptions come from the docs, so the two never disagree. */
export async function FeatureGroups() {
	const [t, locale] = await Promise.all([
		getTranslations("FeaturePage"),
		getLocale(),
	]);
	const labels = getDocLabels(locale);
	return (
		<div className="page-container feature-layout">
			<SectionIndex
				label={t("index")}
				items={groups.map(({ id }) => ({ id, label: t(`groups.${id}.name`) }))}
			/>
			<div>
				{groups.map(({ id, shot, docs }) => (
					<section key={id} id={id} className="feature-group">
						<h2 className="section-heading">{t(`groups.${id}.title`)}</h2>
						<p className="lead">{t(`groups.${id}.body`)}</p>
						<AppShot
							name={shot}
							alt={t(`groups.${id}.alt`)}
							sizes="(max-width: 1000px) 92vw, 900px"
						/>
						<ul>
							{docs.map((slug) => (
								<li key={slug}>
									<Link href={route("docs.$slug", { slug })}>
										<strong>{labels.titles[slug]}</strong>
										<span>{labels.descriptions[slug]}</span>
									</Link>
								</li>
							))}
						</ul>
					</section>
				))}
			</div>
		</div>
	);
}
