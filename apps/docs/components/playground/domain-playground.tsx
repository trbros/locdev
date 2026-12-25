"use client";

import { ArrowRight, Folder, Lock, LockOpen, RotateCw } from "lucide-react";
import { useTranslations } from "next-intl";
import { type ReactNode, useId, useState } from "react";
import { LogoMark } from "@/components/brand";
import { ChoiceSelect } from "@/components/ui/choice-select";
import { CopyButton } from "@/components/ui/copy-button";
import { Input } from "@/components/ui/input";

const NAME = /^[a-z0-9]([a-z0-9-]*[a-z0-9])?$/;

export type PlaygroundStack = { id: string; name: string; command: string };

/** A simulation: it shows the address and the CLI's real output format for a
 *  made-up folder. It never runs a command or touches the visitor's network. */
export function DomainPlayground({
	stacks,
	initialName,
	icons,
}: {
	stacks: PlaygroundStack[];
	initialName: string;
	/** Server-rendered icons by stack id. */
	icons: Record<string, ReactNode>;
}) {
	const t = useTranslations("Home.playground");
	const [typed, setTyped] = useState(initialName);
	const [stackId, setStackId] = useState(stacks[0].id);
	const [https, setHttps] = useState(false);
	const id = useId();
	const name = typed.trim().toLowerCase();
	const valid = NAME.test(name) && name.length <= 63;
	const site = valid ? name : initialName;
	const stack = stacks.find((item) => item.id === stackId) ?? stacks[0];
	const host = `${site}.${https ? "test" : "localhost"}`;
	const url = `${https ? "https" : "http"}://${host}`;
	return (
		<div className="playground">
			<form
				className="playground-form"
				onSubmit={(event) => event.preventDefault()}
			>
				<div>
					<label htmlFor={`${id}-name`}>{t("name")}</label>
					<Input
						id={`${id}-name`}
						value={typed}
						maxLength={48}
						spellCheck={false}
						autoComplete="off"
						autoCapitalize="none"
						aria-invalid={!valid}
						aria-describedby={`${id}-note`}
						onChange={(event) => setTyped(event.target.value)}
						className="font-mono"
					/>
				</div>
				<div>
					<label htmlFor={`${id}-stack`}>{t("stack")}</label>
					<ChoiceSelect
						id={`${id}-stack`}
						label={t("stack")}
						value={stackId}
						onChange={setStackId}
						options={stacks.map((item) => ({
							value: item.id,
							label: item.name,
						}))}
					/>
				</div>
				<div className="playground-switch">
					<span id={`${id}-https`}>{t("https")}</span>
					<button
						type="button"
						role="switch"
						className="toggle"
						aria-checked={https}
						aria-labelledby={`${id}-https`}
						onClick={() => setHttps((value) => !value)}
					/>
				</div>
				<p id={`${id}-note`} data-invalid={!valid} aria-live="polite">
					{valid ? t(https ? "noteTest" : "noteLocalhost") : t("invalid")}
				</p>
			</form>
			<div className="playground-result">
				<div className="playground-route" data-https={https}>
					<span>
						<i>{icons[stack.id] ?? <Folder size={22} />}</i>
						<b>{t("project")}</b>
						<code>127.0.0.1:8100</code>
					</span>
					<em key={`a-${host}-${stack.id}`} aria-hidden="true" />
					<span>
						<i>
							<LogoMark size={26} />
						</i>
						<b>LocDev</b>
						<code>{https ? "proxy :443" : "proxy :80"}</code>
					</span>
					<em key={`b-${host}-${stack.id}`} aria-hidden="true" />
					<span>
						<i>{https ? <Lock size={20} /> : <LockOpen size={20} />}</i>
						<b>{t("browser")}</b>
						<code>{https ? ".test" : ".localhost"}</code>
					</span>
				</div>
				<div className="playground-address">
					<RotateCw size={14} aria-hidden="true" />
					<output htmlFor={`${id}-name ${id}-stack`} aria-live="polite">
						<span>{https ? "https://" : "http://"}</span>
						<strong>{site}</strong>
						<span>{https ? ".test" : ".localhost"}</span>
					</output>
					<CopyButton value={url} label={t("copyUrl")} />
				</div>
				{/* biome-ignore lint/a11y/noNoninteractiveTabindex: a scrollable region must be reachable by keyboard */}
				<div className="terminal-body playground-terminal" tabIndex={0}>
					{https && (
						<>
							<span className="tok-dim"># {t("once")}</span>
							{"\n"}
							<span className="tok-prompt">$ </span>
							<span className="tok-cmd">locdev dns install</span>
							{"\n"}
							<span className="tok-prompt">$ </span>
							<span className="tok-cmd">locdev tls trust</span>
							{"\n\n"}
						</>
					)}
					<span className="tok-prompt">~/Code/{site} $ </span>
					<span className="tok-cmd">locdev add . </span>
					<span className="tok-flag">--start</span>
					{`\nregistered ${site}\n`}
					<span className="tok-ok">●</span> {site}.test{"  "}
					<span className="tok-ok">running</span>
					{"\n"}
					<span className="tok-dim">{"  stack    "}</span>
					{stack.name}
					{"\n"}
					<span className="tok-dim">{"  command  "}</span>
					{stack.command}
					{"\n"}
					<span className="tok-dim">{"  direct   "}</span>
					http://127.0.0.1:8100
					{"\n\n"}
					<span className="tok-ok">
						<ArrowRight size={13} className="inline" aria-hidden="true" /> {url}
					</span>
				</div>
				<p className="playground-disclaimer">{t("simulation")}</p>
			</div>
		</div>
	);
}
