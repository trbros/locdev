import { Heart } from "lucide-react";
import { getFormatter, getTranslations } from "next-intl/server";
import { GitHub } from "@/components/system-icons";
import { Link } from "@/i18n/navigation";
import { appVersion } from "@/lib/app-version";
import { getReleaseFeed } from "@/lib/github-releases";
import { selectRelease } from "@/lib/releases";
import { githubRepo, repository } from "@/lib/repository";

export async function OpenSource() {
	const [t, format, feed] = await Promise.all([
		getTranslations("Home.open"),
		getFormatter(),
		getReleaseFeed(),
	]);
	const release = selectRelease(feed.releases, "stable");
	const facts = [
		[t("license"), "Apache-2.0"],
		[
			t("latest"),
			release
				? `${release.tag} · ${format.dateTime(new Date(release.publishedAt), { dateStyle: "medium" })}`
				: appVersion,
		],
		[t("core"), t("coreValue")],
		[t("languages"), "Português, English, Español, 日本語"],
		[t("network"), t("networkValue")],
	];
	return (
		<section className="open-source rule-top">
			<div className="page-container section-pad">
				<div>
					<h2 className="section-heading">{t("title")}</h2>
					<p className="lead">{t("body")}</p>
					<div className="actions">
						<a
							href={githubRepo}
							target="_blank"
							rel="noopener noreferrer"
							className="btn-outline"
						>
							<GitHub className="size-[18px]" aria-hidden="true" />
							{t("github")}
						</a>
						<Link href="/contribute" className="btn-outline">
							{t("contribute")}
						</Link>
						<Link href="/donate" className="btn-outline">
							<Heart size={17} aria-hidden="true" />
							{t("donate")}
						</Link>
					</div>
				</div>
				<div className="open-facts">
					<p>
						<GitHub className="size-4" aria-hidden="true" />
						{repository.slug}
					</p>
					<dl>
						{facts.map(([name, value]) => (
							<div key={name}>
								<dt>{name}</dt>
								<dd>{value}</dd>
							</div>
						))}
					</dl>
					<Link href="/changelog" className="text-link">
						{t("changelog")}
					</Link>
				</div>
			</div>
		</section>
	);
}
