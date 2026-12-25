"use client";

import { ArrowRight, ArrowUpRight, Download } from "lucide-react";
import { useTranslations } from "next-intl";
import { type ReactNode, useState } from "react";
import {
	architectureName,
	byPreference,
	systems,
} from "@/components/releases/systems";
import { ChoiceSelect } from "@/components/ui/choice-select";
import { CommandBlock } from "@/components/ui/command-block";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Link } from "@/i18n/navigation";
import {
	cliInstallCommands,
	executableInstallCommand,
	sourceInstallCommands,
} from "@/lib/install-commands";
import { assetFormat, type ReleaseAsset } from "@/lib/releases";
import { getLocdevCommands } from "@/lib/stack-workflow";
import { stacks } from "@/lib/stacks";
import { usePlatform } from "@/lib/use-platform";

function Step({
	id,
	title,
	body,
	children,
}: {
	id: string;
	title: string;
	body?: string;
	children: ReactNode;
}) {
	return (
		<li id={id}>
			<h2 className="sub-heading">{title}</h2>
			{body && <p>{body}</p>}
			{children}
		</li>
	);
}

export function InstallGuide({ assets }: { assets: ReleaseAsset[] }) {
	const t = useTranslations("Start");
	const { platform, setPlatform } = usePlatform();
	const [stackId, setStackId] = useState("laravel");
	const stack = stacks.find((item) => item.id === stackId) ?? stacks[0];
	const windows = platform === "windows";
	const installers = assets
		.filter((asset) => asset.kind === "desktop" && asset.platform === platform)
		.sort(byPreference);
	const run =
		installers[0] && executableInstallCommand(installers[0], platform);
	// The commands use POSIX quoting; PowerShell escapes apostrophes differently.
	const project = getLocdevCommands(stack)
		.join("\n")
		.replaceAll("'\\''", windows ? "''" : "'\\''");
	return (
		<>
			<fieldset className="guide-system segmented" aria-label={t("system")}>
				{systems.map(({ id, name, Icon }) => (
					<button
						key={id}
						type="button"
						aria-pressed={platform === id}
						onClick={() => setPlatform(id)}
					>
						<Icon aria-hidden="true" />
						{name}
					</button>
				))}
			</fieldset>
			<ol className="guide-steps">
				<Step id="install" title={t("install.title")}>
					<Tabs defaultValue="app" className="guide-methods">
						<TabsList className="line-tabs" aria-label={t("install.method")}>
							{(["app", "terminal", "source"] as const).map((method) => (
								<TabsTrigger key={method} value={method}>
									{t(`install.${method}`)}
								</TabsTrigger>
							))}
						</TabsList>
						<TabsContent value="app">
							<p>{t(`install.app_${platform}`)}</p>
							{installers.length > 0 ? (
								<div className="guide-files">
									{installers.map((asset) => (
										<a key={asset.id} href={asset.url} className="btn-outline">
											<Download size={16} aria-hidden="true" />
											{assetFormat(asset.name)}
											<small>{architectureName(asset)}</small>
										</a>
									))}
								</div>
							) : (
								<Link href="/download" className="btn-outline">
									{t("install.downloads")}
								</Link>
							)}
							{run && platform === "linux" && <CommandBlock command={run} />}
							<p>{t("install.path")}</p>
						</TabsContent>
						<TabsContent value="terminal">
							<p>{t("install.terminalBody")}</p>
							<CommandBlock command={cliInstallCommands(platform).code} />
							<p>
								{t(
									windows
										? "install.terminal_windows"
										: "install.terminal_unix",
								)}
							</p>
						</TabsContent>
						<TabsContent value="source">
							<p>
								{t("install.sourceBody")}{" "}
								<a
									className="text-link"
									href={`https://v2.tauri.app/start/prerequisites/#${platform}`}
									target="_blank"
									rel="noopener noreferrer"
								>
									{t("install.prereqs")}
									<ArrowUpRight size={15} aria-hidden="true" />
								</a>
							</p>
							<CommandBlock
								command={sourceInstallCommands(platform, "desktop").code}
							/>
							<p>{t("install.sourceOut")}</p>
						</TabsContent>
					</Tabs>
				</Step>
				<Step id="check" title={t("check.title")} body={t("check.body")}>
					<CommandBlock command={"locdev start\nlocdev doctor"} />
				</Step>
				<Step id="site" title={t("site.title")} body={t("site.body")}>
					<ChoiceSelect
						id="guide-stack"
						label={t("site.stack")}
						value={stackId}
						onChange={setStackId}
						options={stacks.map((item) => ({
							value: item.id,
							label: item.name,
						}))}
					/>
					<CommandBlock command={project} />
					{!stack.commands.run && (
						<p className="notice-line">{t("site.missing")}</p>
					)}
					<p>{t("site.note")}</p>
					<Link href={`/configure?stack=${stack.id}`} className="text-link">
						{t("site.customize")}
						<ArrowRight size={15} aria-hidden="true" />
					</Link>
				</Step>
				<Step id="https" title={t("https.title")} body={t("https.body")}>
					<CommandBlock command={"locdev dns install\nlocdev tls trust"} />
					<p>{t("https.undo")}</p>
					<CommandBlock command={"locdev dns uninstall\nlocdev tls untrust"} />
				</Step>
			</ol>
		</>
	);
}
