"use client";
import { Download } from "lucide-react";
import { useSearchParams } from "next/navigation";
import { useTranslations } from "next-intl";
import { type ReactNode, useState } from "react";
import { Checkbox } from "@/components/ui/checkbox";
import { ChoiceSelect } from "@/components/ui/choice-select";
import { CommandBlock } from "@/components/ui/command-block";
import { CopyButton } from "@/components/ui/copy-button";
import { Input } from "@/components/ui/input";
import { buildProjectRecipe, type RecipeInput } from "@/lib/project-recipe";
import { stacks } from "@/lib/stacks";

/** Starts on the stack a link asked for (`?stack=nextjs`). */
export function ProjectGeneratorFromUrl() {
	const stack = useSearchParams().get("stack") ?? undefined;
	return <ProjectGenerator key={stack} initialStack={stack} />;
}

/** TOML with its tables and keys marked. */
function Toml({ code }: { code: string }) {
	return (
		<div className="command-line toml">
			{/* biome-ignore lint/a11y/noNoninteractiveTabindex: a scrollable region must be reachable by keyboard */}
			<pre tabIndex={0}>
				<code>
					{code.split("\n").map((line, index): ReactNode => {
						const key = /^[\w.-]+(?= =)/.exec(line)?.[0];
						return (
							<span key={`${index}-${line}`}>
								{line.startsWith("[") ? (
									<b>{line}</b>
								) : key ? (
									<>
										<i>{key}</i>
										{line.slice(key.length)}
									</>
								) : (
									line
								)}
								{"\n"}
							</span>
						);
					})}
				</code>
			</pre>
			<CopyButton value={code} />
		</div>
	);
}

export function ProjectGenerator({
	initialStack = "laravel",
}: {
	initialStack?: string;
}) {
	const t = useTranslations("Generator");
	const first = stacks.find((s) => s.id === initialStack) ?? stacks[0];
	const [stackId, setStackId] = useState(first.id as string);
	const [name, setName] = useState("my-app");
	const [path, setPath] = useState("/home/user/Code/my-app");
	const [command, setCommand] = useState(first.commands.run ?? "");
	const [port, setPort] = useState("8100");
	const [autoStart, setAutoStart] = useState(false);
	const [shell, setShell] = useState<RecipeInput["shell"]>("posix");
	const [tab, setTab] = useState<"cli" | "toml">("cli");
	const stack = stacks.find((s) => s.id === stackId) ?? first;
	const result = buildProjectRecipe({
		stack,
		name,
		path,
		command,
		port,
		autoStart,
		shell,
	});
	function download() {
		const blob = new Blob([`${result.toml}\n`], {
			type: "application/toml;charset=utf-8",
		});
		const url = URL.createObjectURL(blob);
		const a = document.createElement("a");
		a.href = url;
		a.download = "projects.toml";
		a.click();
		setTimeout(() => URL.revokeObjectURL(url), 1000);
	}
	const fields = [
		{ id: "name", error: "nameError", value: name, set: setName },
		{ id: "path", error: "pathError", value: path, set: setPath },
		{ id: "command", error: "commandError", value: command, set: setCommand },
		{ id: "port", error: "portError", value: port, set: setPort },
	] as const;
	return (
		<div className="generator">
			<form onSubmit={(event) => event.preventDefault()}>
				<h2 className="sub-heading">{t("project")}</h2>
				<div className="field">
					<label htmlFor="generator-stack">{t("stack")}</label>
					<ChoiceSelect
						id="generator-stack"
						label={t("stack")}
						value={stackId}
						onChange={(value) => {
							setStackId(value);
							setCommand(
								stacks.find((s) => s.id === value)?.commands.run ?? "",
							);
						}}
						options={stacks.map((s) => ({ value: s.id, label: s.name }))}
					/>
				</div>
				{fields.map(({ id, error, value, set }) => {
					const invalid = result.errors.includes(error);
					return (
						<div className="field" key={id} data-field={id}>
							<label htmlFor={`project-${id}`}>{t(id)}</label>
							<Input
								id={`project-${id}`}
								value={value}
								inputMode={id === "port" ? "numeric" : undefined}
								spellCheck={false}
								autoCapitalize="none"
								onChange={(event) => set(event.target.value)}
								aria-invalid={invalid}
								aria-describedby={
									invalid
										? `project-${id}-error`
										: id === "command"
											? "command-help"
											: undefined
								}
							/>
							{invalid && (
								<p className="field-error" id={`project-${id}-error`}>
									{t(error)}
								</p>
							)}
							{id === "command" && (
								<p id="command-help">{t("portHelp", { port: "{port}" })}</p>
							)}
						</div>
					);
				})}
				<div className="field">
					<label htmlFor="generator-shell">{t("shell")}</label>
					<ChoiceSelect
						id="generator-shell"
						label={t("shell")}
						value={shell}
						onChange={(value) => {
							setShell(value as RecipeInput["shell"]);
							if (path === "/home/user/Code/my-app" && value === "powershell")
								setPath("C:\\Code\\my-app");
							if (path === "C:\\Code\\my-app" && value === "posix")
								setPath("/home/user/Code/my-app");
						}}
						options={[
							{ value: "posix", label: "Bash / Zsh / POSIX" },
							{ value: "powershell", label: "PowerShell" },
						]}
					/>
				</div>
				<label htmlFor="project-auto-start" className="field-check">
					<Checkbox
						id="project-auto-start"
						checked={autoStart}
						onCheckedChange={setAutoStart}
					/>
					{t("autoStart")}
				</label>
			</form>
			<section className="generator-output" aria-labelledby="recipe-title">
				<div>
					<h2 className="sub-heading" id="recipe-title">
						{t("preview")}
					</h2>
					<fieldset className="segmented" aria-label={t("format")}>
						{(["cli", "toml"] as const).map((value) => (
							<button
								key={value}
								type="button"
								aria-pressed={tab === value}
								onClick={() => setTab(value)}
							>
								{value.toUpperCase()}
							</button>
						))}
					</fieldset>
				</div>
				<p role="status" data-ready={!result.errors.length}>
					{t(result.errors.length ? "fixFields" : "ready")}
				</p>
				{!result.errors.length &&
					(tab === "cli" ? (
						<CommandBlock command={result.cli} />
					) : (
						<>
							<Toml code={result.toml} />
							<button
								type="button"
								className="btn-outline small"
								onClick={download}
							>
								<Download size={15} aria-hidden="true" />
								{t("save")}
							</button>
							<p className="notice-line">{t("registryNote")}</p>
						</>
					))}
				<p>{t("privacy")}</p>
			</section>
		</div>
	);
}
