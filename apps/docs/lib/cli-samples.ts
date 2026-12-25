/** Output captured from the released CLI (v0.19.2, daemon 0.18.2) on Linux,
 *  with the project path shortened. Each line is a list of [tone, text]. */
export type Tone = "ok" | "dim" | "flag" | "str" | "url" | "plain";
export type Segment = readonly [Tone, string];
export type CliSample = {
	id: "add" | "list" | "status" | "doctor";
	command: string;
	output: readonly (readonly Segment[])[];
};

const field = (name: string, value: string, tone: Tone = "plain") =>
	[
		["dim", `  ${name.padEnd(9)}`],
		[tone, value],
	] as const;
const check = (name: string, detail: string) =>
	[
		["ok", "✓ "],
		["plain", name.padEnd(15)],
		["dim", detail],
	] as const;

export const cliSamples: readonly CliSample[] = [
	{
		id: "add",
		command: "locdev add . --start",
		output: [
			[["plain", "registered minha-loja"]],
			[
				["ok", "● "],
				["plain", "minha-loja.test  "],
				["ok", "running"],
			],
			field("stack", "Node.js"),
			field("path", "~/Code/minha-loja"),
			field("command", "npm run dev"),
			field("url", "http://minha-loja.test", "url"),
			field("https", "https://minha-loja.test", "url"),
			field("direct", "http://127.0.0.1:8100"),
		],
	},
	{
		id: "list",
		command: "locdev list",
		output: [
			["○ ", "blog.test        ", "Node.js   ", "8101  ~/Code/blog"],
			["● ", "docs.test        ", "HTML5     ", "8102  ~/Code/docs"],
			["● ", "minha-loja.test  ", "Node.js   ", "8100  ~/Code/minha-loja"],
			["○ ", "painel.test      ", "Next.js   ", "8103  ~/Code/painel"],
		].map(
			([dot, name, stack, rest]) =>
				[
					[dot === "● " ? "ok" : "dim", dot],
					["plain", name],
					["str", stack],
					["dim", rest],
				] as const,
		),
	},
	{
		id: "status",
		command: "locdev status",
		output: [
			[
				["ok", "● "],
				["plain", "daemon running  "],
				["dim", "pid 16746 · up 2m"],
			],
			field("version", "0.18.2 (protocol 2)"),
			field("projects", "4 registered, 2 running"),
			field("proxy", "127.0.0.1:80 · *.test"),
			field("dns", "127.0.0.1:10053 · *.test not resolving"),
			field("https", "127.0.0.1:443 · CA not trusted (locdev tls trust)"),
		],
	},
	{
		id: "doctor",
		command: "locdev doctor",
		output: [
			check("Daemon", "running (pid 16746, v0.18.2)"),
			check("HTTP proxy", "listening on 127.0.0.1:80"),
			check("HTTPS proxy", "listening on 127.0.0.1:443"),
			[
				["flag", "i "],
				["plain", "Local CA       "],
				["dim", "not trusted yet, so browsers warn on https://"],
			],
			[
				["url", "  → "],
				["plain", "locdev tls trust"],
			],
			check("DNS server", "answering *.test on 127.0.0.1:10053"),
			check("Node.js", "/usr/bin/node"),
		],
	},
];
export const cliSampleVersion = "v0.19.2";
