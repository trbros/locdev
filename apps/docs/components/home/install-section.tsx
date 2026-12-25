import { getTranslations } from "next-intl/server";
import { getReleaseFeed } from "@/lib/github-releases";
import { cliInstallCommands } from "@/lib/install-commands";
import { selectRelease } from "@/lib/releases";
import { githubReleases } from "@/lib/repository";
import { InstallPicker } from "./install-picker";

export async function InstallSection() {
	const [t, feed] = await Promise.all([
		getTranslations("Home.install"),
		getReleaseFeed(),
	]);
	const release = selectRelease(feed.releases, "stable");
	return (
		<section
			className="page-container section-pad install-section"
			id="install"
		>
			<div>
				<h2 className="section-heading">{t("title")}</h2>
				<p className="lead">{t("body")}</p>
			</div>
			<InstallPicker
				release={
					release && {
						tag: release.tag,
						assets: release.assets.filter((asset) => asset.kind === "desktop"),
					}
				}
				releasesUrl={githubReleases}
				commands={{
					windows: cliInstallCommands("windows").code,
					macos: cliInstallCommands("macos").code,
					linux: cliInstallCommands("linux").code,
				}}
			/>
		</section>
	);
}
