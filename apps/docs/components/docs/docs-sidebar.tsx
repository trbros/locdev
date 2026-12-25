import { ArrowRight, ChevronDown } from "lucide-react";
import { getTranslations } from "next-intl/server";
import { DocsNavScroll } from "@/components/docs/docs-nav-scroll";
import { DocsVersionSelector } from "@/components/docs/docs-version-selector";
import { Link } from "@/i18n/navigation";
import { appVersion } from "@/lib/app-version";
import { getChangelog } from "@/lib/changelog";
import { docGroups } from "@/lib/docs";
import { getDocLabels } from "@/lib/docs-labels";
import { route } from "@/lib/routes.generated";

export async function DocsSidebar({
	locale,
	slug,
}: {
	locale: string;
	slug?: string;
}) {
	const labels = getDocLabels(locale);
	const versionLabels = await getTranslations("DocsVersion");
	// The current version first, then the earlier ones from the changelog.
	const earlier = (await getChangelog(locale))
		.map((entry) => `v${entry.version}`)
		.filter((version) => version !== "vUnreleased" && version !== appVersion);
	const versions = [appVersion, ...earlier].map((version) => ({
		value: version,
		label: `${version} · ${versionLabels(version === appVersion ? "current" : "changes")}`,
	}));
	const navigation = (
		<nav aria-label={labels.all}>
			<DocsNavScroll current={slug ?? "index"}>
				<Link
					href={route("docs")}
					data-doc-slug="index"
					aria-current={slug ? undefined : "page"}
				>
					{labels.all}
				</Link>
				{docGroups.map((group) => (
					<div key={group.id}>
						<p>{labels.groups[group.id]}</p>
						<ul>
							{group.slugs.map((item) => (
								<li key={item}>
									<Link
										href={route("docs.$slug", { slug: item })}
										data-doc-slug={item}
										aria-current={item === slug ? "page" : undefined}
									>
										{labels.titles[item]}
									</Link>
								</li>
							))}
						</ul>
					</div>
				))}
			</DocsNavScroll>
			<div className="docs-version">
				<DocsVersionSelector
					version={appVersion}
					versions={versions}
					label={versionLabels("label")}
				/>
				<Link href={`/changelog#${appVersion}`}>
					{versionLabels("whatsNew", { version: appVersion })}
					<ArrowRight size={14} aria-hidden="true" />
				</Link>
			</div>
		</nav>
	);
	return (
		<div className="docs-sidebar">
			<div className="docs-sidebar-pane">{navigation}</div>
			<details key={slug ?? "index"}>
				<summary>
					{slug
						? labels.titles[slug as keyof typeof labels.titles]
						: labels.all}
					<ChevronDown size={18} aria-hidden="true" />
				</summary>
				{navigation}
			</details>
		</div>
	);
}
