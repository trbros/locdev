"use client";

import { ArrowUpRight, Download } from "lucide-react";
import { useFormatter, useTranslations } from "next-intl";
import { CommandBlock } from "@/components/ui/command-block";
import { CopyButton } from "@/components/ui/copy-button";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import type { ReleasePlatform } from "@/lib/releases";
import { assetFormat, type ReleaseAsset } from "@/lib/releases";
import { githubReleases } from "@/lib/repository";
import { usePlatform } from "@/lib/use-platform";
import { architectureName, byPreference, systems } from "./systems";

const verify: Record<ReleasePlatform, string> = {
	windows: "Get-FileHash .\\LocDev*.exe -Algorithm SHA256",
	macos: "shasum -a 256 -c SHA256SUMS --ignore-missing",
	linux: "sha256sum -c SHA256SUMS --ignore-missing",
};

function Files({ assets }: { assets: ReleaseAsset[] }) {
	const t = useTranslations("Download");
	const format = useFormatter();
	return (
		<ul className="download-files">
			{assets.map((asset) => {
				const name = `${assetFormat(asset.name)} ${architectureName(asset)}`;
				return (
					<li key={asset.id}>
						<a href={asset.url}>
							<span className="sr-only">{t("get", { name })}:</span>
							<Download size={18} aria-hidden="true" />
							<strong>{assetFormat(asset.name)}</strong>
							<span>{architectureName(asset)}</span>
							<small>
								{format.number(asset.size / 1e6, { maximumFractionDigits: 1 })}{" "}
								MB
							</small>
						</a>
						{asset.sha256 && (
							<div>
								<code title={asset.sha256}>{asset.sha256}</code>
								<CopyButton
									value={asset.sha256}
									label={t("copySum", { name })}
								/>
							</div>
						)}
					</li>
				);
			})}
		</ul>
	);
}

/** Every system's files are in the page's HTML; the tabs only choose which
 *  one is showing. */
export function DownloadPicker({
	assets,
	commands,
}: {
	assets: ReleaseAsset[];
	commands: Record<ReleasePlatform, string>;
}) {
	const t = useTranslations("Download");
	const { platform, setPlatform, own } = usePlatform();
	const sums = assets.find((asset) => asset.kind === "checksum");
	return (
		<Tabs
			value={platform}
			onValueChange={(value) => setPlatform(value as ReleasePlatform)}
			className="download-picker"
		>
			<TabsList className="download-systems" aria-label={t("systems")}>
				{systems.map(({ id, name, Icon }) => (
					<TabsTrigger key={id} value={id}>
						<Icon aria-hidden="true" />
						<span>
							{name}
							{own === id && <small>{t("detected")}</small>}
						</span>
					</TabsTrigger>
				))}
			</TabsList>
			{systems.map(({ id }) => {
				const own = assets
					.filter((asset) => asset.platform === id)
					.sort(byPreference);
				const apps = own.filter((asset) => asset.kind === "desktop");
				const archives = own.filter((asset) => asset.kind === "cli");
				return (
					<TabsContent
						key={id}
						value={id}
						keepMounted
						className="download-panel"
					>
						<div>
							<section>
								<h2 className="sub-heading">{t("desktop")}</h2>
								<p>{t("desktopBody")}</p>
								{apps.length > 0 ? (
									<Files assets={apps} />
								) : (
									<div className="notice-line">
										{t(assets.length ? "noAsset" : "none")}{" "}
										<a
											className="text-link"
											href={githubReleases}
											target="_blank"
											rel="noopener noreferrer"
										>
											{t("openGithub")}
											<ArrowUpRight size={15} aria-hidden="true" />
										</a>
									</div>
								)}
							</section>
							<section>
								<h2 className="sub-heading">{t("cli")}</h2>
								<p>{t("cliBody")}</p>
								<CommandBlock command={commands[id]} />
								{archives.length > 0 && (
									<>
										<p>{t("cliManual")}</p>
										<Files assets={archives} />
									</>
								)}
							</section>
						</div>
						<aside>
							<h2>{t("needs")}</h2>
							<p>{t(`os.${id}.req`)}</p>
							<h2>{t("firstTitle")}</h2>
							<p>{t(`os.${id}.warn`)}</p>
							{id !== "linux" && <p>{t("developmentNotice")}</p>}
							<h2>{t("verify")}</h2>
							<p>{t(id === "windows" ? "verifyWindows" : "verifyBody")}</p>
							<CommandBlock command={verify[id]} />
							{sums && (
								<a className="text-link" href={sums.url}>
									<Download size={15} aria-hidden="true" />
									SHA256SUMS
								</a>
							)}
							<p>{t("updates")}</p>
						</aside>
					</TabsContent>
				);
			})}
		</Tabs>
	);
}
