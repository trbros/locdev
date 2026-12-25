"use client";

import { ArrowUpRight, Link2, SlidersHorizontal } from "lucide-react";
import { useLocale, useTranslations } from "next-intl";
import { useState } from "react";
import { CommandBlock } from "@/components/ui/command-block";
import {
	DialogContent,
	DialogDescription,
	DialogTitle,
} from "@/components/ui/dialog";
import { type AppLocale, localizedPathname } from "@/i18n/locales";
import { Link } from "@/i18n/navigation";
import { stackLocationHref } from "@/lib/stack-links";
import { frameworkCommands, getLocdevCommands } from "@/lib/stack-workflow";
import { type Stack, stages } from "@/lib/stacks";
import { StackIcon } from "./stack-icon";

export function StackWorkflowDialog({ stack }: { stack: Stack }) {
	const t = useTranslations("Stacks");
	const locale = useLocale();
	const [shareStatus, setShareStatus] = useState<{
		id: string;
		status: "copied" | "failed";
	} | null>(null);
	async function share() {
		try {
			const path = stackLocationHref(
				localizedPathname("/stacks", locale as AppLocale),
				new URLSearchParams(window.location.search),
				{ stack: stack.id, workflow: "1" },
			);
			await navigator.clipboard.writeText(
				new URL(path, window.location.origin).href,
			);
			setShareStatus({ id: stack.id, status: "copied" });
		} catch {
			setShareStatus({ id: stack.id, status: "failed" });
		}
	}
	const status = shareStatus?.id === stack.id ? shareStatus.status : null;
	return (
		<DialogContent className="detail-dialog" closeLabel={t("closeWorkflow")}>
			<header>
				<StackIcon stack={stack} className="size-10" />
				<div>
					<DialogTitle className="sub-heading">{stack.name}</DialogTitle>
					<p>{t(`support.${stack.support}`)}</p>
				</div>
			</header>
			<DialogDescription>{t("workflowDescription")}</DialogDescription>
			<section>
				<h3>{t("locdevCommands")}</h3>
				<CommandBlock command={getLocdevCommands(stack).join("\n")} />
				{!stack.commands.run && (
					<p className="notice-line">{t("missingServer")}</p>
				)}
				<p>{t("portNote", { port: "{port}" })}</p>
			</section>
			<section>
				<h3>{t("nativeCommands")}</h3>
				<dl className="stage-list">
					{stages.map((stage) => (
						<div key={stage}>
							<dt>{t(`stages.${stage}`)}</dt>
							<dd>
								{stack.commands[stage] ? (
									<CommandBlock command={stack.commands[stage]} />
								) : (
									t(stage === "deploy" ? "providerCommand" : "projectCommand")
								)}
							</dd>
						</div>
					))}
					<div>
						<dt>{t("specificCommand")}</dt>
						<dd>
							<CommandBlock command={frameworkCommands[stack.id]} />
						</dd>
					</div>
				</dl>
				<p>{t("toolsNote")}</p>
			</section>
			<footer>
				<Link href={`/configure?stack=${stack.id}`} className="btn-ember small">
					<SlidersHorizontal size={16} aria-hidden="true" />
					{t("configure")}
				</Link>
				<button type="button" className="btn-outline small" onClick={share}>
					<Link2 size={16} aria-hidden="true" />
					{status
						? t(status === "copied" ? "linkCopied" : "linkFailed")
						: t("share")}
				</button>
				<a
					className="btn-outline small"
					href={stack.docs}
					target="_blank"
					rel="noopener noreferrer"
				>
					{t("officialDocs")}
					<ArrowUpRight size={16} aria-hidden="true" />
				</a>
				<span className="sr-only" role="status">
					{status && t(status === "copied" ? "linkCopied" : "linkFailed")}
				</span>
			</footer>
		</DialogContent>
	);
}
