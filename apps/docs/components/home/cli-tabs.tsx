"use client";

import { useTranslations } from "next-intl";
import { type ReactNode, useEffect, useRef, useState } from "react";
import { CopyButton } from "@/components/ui/copy-button";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import type { CliSample } from "@/lib/cli-samples";

function Command({ text }: { text: string }) {
	return text.split(" ").map((word, index) => (
		<span key={word} className={word.startsWith("--") ? "tok-flag" : "tok-cmd"}>
			{index ? " " : ""}
			{word}
		</span>
	));
}

/** Types the command, then shows its output. The full text is in the page from
 *  the start (the untyped rest is only invisible), so nothing shifts and
 *  screen readers and search engines get all of it. */
function Session({ sample, play }: { sample: CliSample; play: boolean }) {
	const [typed, setTyped] = useState(sample.command.length);
	useEffect(() => {
		if (
			!play ||
			window.matchMedia("(prefers-reduced-motion: reduce)").matches
		) {
			setTyped(sample.command.length);
			return;
		}
		setTyped(0);
		const timer = window.setInterval(
			() =>
				setTyped((count) => {
					if (count >= sample.command.length) {
						clearInterval(timer);
						return count;
					}
					return count + 1;
				}),
			38,
		);
		return () => clearInterval(timer);
	}, [play, sample]);
	const done = typed >= sample.command.length;
	return (
		<div className="terminal-body cli-session">
			<span className="tok-prompt">~/Code/minha-loja $ </span>
			{done ? (
				<Command text={sample.command} />
			) : (
				<>
					<span className="tok-cmd">{sample.command.slice(0, typed)}</span>
					<span className="caret" aria-hidden="true" />
					<span className="sr-only">{sample.command.slice(typed)}</span>
				</>
			)}
			<div className="cli-output" data-done={done}>
				{sample.output.map((line) => (
					<div key={line.map(([, text]) => text).join("")}>
						{line.map(([tone, text]) => (
							<span
								key={text}
								className={tone === "plain" ? "" : `tok-${tone}`}
							>
								{text}
							</span>
						))}
					</div>
				))}
				<span className="tok-prompt">~/Code/minha-loja $ </span>
				<span className="caret" aria-hidden="true" />
			</div>
		</div>
	);
}

export function CliTabs({
	samples,
	tui,
	note,
}: {
	samples: readonly CliSample[];
	tui: ReactNode;
	note: string;
}) {
	const t = useTranslations("Home.cli");
	const [active, setActive] = useState<string>("add");
	const [seen, setSeen] = useState(false);
	const root = useRef<HTMLDivElement>(null);
	useEffect(() => {
		if (!root.current) return;
		const observer = new IntersectionObserver(
			([entry]) => {
				if (!entry.isIntersecting) return;
				setSeen(true);
				observer.disconnect();
			},
			{ threshold: 0.4 },
		);
		observer.observe(root.current);
		return () => observer.disconnect();
	}, []);
	const command =
		samples.find((sample) => sample.id === active)?.command ?? "locdev";
	return (
		<div ref={root} className="cli-demo">
			<Tabs value={active} onValueChange={(value) => setActive(String(value))}>
				<div className="terminal">
					<div className="terminal-bar">
						<TabsList
							className="cli-tablist"
							aria-label={t("tabs")}
							activateOnFocus
						>
							{samples.map(({ id }) => (
								<TabsTrigger key={id} value={id}>
									{t(id)}
								</TabsTrigger>
							))}
							<TabsTrigger value="tui">{t("tui")}</TabsTrigger>
						</TabsList>
						<CopyButton value={command} label={`${t("copy")}: ${command}`} />
					</div>
					{samples.map((sample) => (
						<TabsContent key={sample.id} value={sample.id}>
							<Session sample={sample} play={seen && active === sample.id} />
						</TabsContent>
					))}
					<TabsContent value="tui">{tui}</TabsContent>
				</div>
			</Tabs>
			<p className="cli-note">{note}</p>
		</div>
	);
}
