"use client";

import { ArrowRight, ArrowUpRight, Download } from "lucide-react";
import { useFormatter, useTranslations } from "next-intl";
import {
	architectureName,
	byPreference,
	systems,
} from "@/components/releases/systems";
import { CopyButton } from "@/components/ui/copy-button";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Link } from "@/i18n/navigation";
import {
	assetFormat,
	type ReleaseAsset,
	type ReleasePlatform,
} from "@/lib/releases";
import { route } from "@/lib/routes.generated";
import { usePlatform } from "@/lib/use-platform";

export function InstallPicker({
	release,
	releasesUrl,
	commands,
}: {
	release: { tag: string; assets: ReleaseAsset[] } | null;
	releasesUrl: string;
	commands: Record<ReleasePlatform, string>;
}) {
	const t = useTranslations("Home.install");
	const format = useFormatter();
	const { platform, setPlatform, own } = usePlatform();
	return (
		<Tabs
			value={platform}
			onValueChange={(value) => setPlatform(value as ReleasePlatform)}
			className="install-picker panel"
		>
			<TabsList className="install-tabs" aria-label={t("platforms")}>
				{systems.map(({ id, name, Icon }) => (
					<TabsTrigger key={id} value={id}>
						<Icon className="size-5" aria-hidden="true" />
						<span>
							{name}
							{own === id && <small>{t("detected")}</small>}
						</span>
					</TabsTrigger>
				))}
			</TabsList>
			{systems.map(({ id }) => {
				const assets =
					release?.assets
						.filter((asset) => asset.platform === id)
						.sort(byPreference) ?? [];
				return (
					<TabsContent
						key={id}
						value={id}
						className="install-panel"
						keepMounted
					>
						{release && assets.length > 0 ? (
							<ul className="install-files">
								{[
									...new Set(assets.map((asset) => assetFormat(asset.name))),
								].map((name) => (
									<li key={name}>
										<strong>{name}</strong>
										<div>
											{assets
												.filter((asset) => assetFormat(asset.name) === name)
												.map((asset) => {
													const label =
														architectureName(asset) || t("download");
													return (
														<a
															key={asset.id}
															href={asset.url}
															className="install-get"
														>
															<Download size={16} aria-hidden="true" />
															<span className="sr-only">{`${t("download")} ${name}`}</span>
															{label}
															<small>
																{format.number(asset.size / 1e6, {
																	maximumFractionDigits: 1,
																})}{" "}
																MB
															</small>
														</a>
													);
												})}
										</div>
									</li>
								))}
							</ul>
						) : (
							<p className="install-none">
								{t("unavailable")}{" "}
								<a
									href={releasesUrl}
									target="_blank"
									rel="noopener noreferrer"
									className="text-link"
								>
									{t("openReleases")}
									<ArrowUpRight size={15} aria-hidden="true" />
								</a>
							</p>
						)}
						<p className="install-note">
							{release && `${release.tag}. `}
							{t(`req.${id}`)} {id !== "linux" && t("warning")}
						</p>
						<div className="install-command">
							<p>{t("terminal")}</p>
							<div>
								{/* biome-ignore lint/a11y/noNoninteractiveTabindex: a scrollable region must be reachable by keyboard */}
								<pre tabIndex={0}>
									<code>{commands[id]}</code>
								</pre>
								<CopyButton value={commands[id]} />
							</div>
						</div>
					</TabsContent>
				);
			})}
			<div className="install-links">
				<Link href="/download" className="text-link">
					{t("all")}
					<ArrowRight size={15} aria-hidden="true" />
				</Link>
				<Link
					href={route("docs.$slug", { slug: "installation" })}
					className="text-link"
				>
					{t("guide")}
					<ArrowRight size={15} aria-hidden="true" />
				</Link>
			</div>
		</Tabs>
	);
}
