/** `locdev` with no arguments, drawn from the TUI's own text (v0.19.2). The
 *  interface is in English in every language of the app's terminal. */
const sites = [
	["blog.test", "Node.js", false],
	["docs.test", "HTML5", true],
	["minha-loja.test", "Node.js", true],
	["painel.test", "Next.js", false],
] as const;
const menu = [
	["⌂", "Dashboard"],
	["◇", "Sites"],
	["≡", "Services"],
	["λ", "Runtimes"],
	["»", "Processes"],
	["@", "Mailbox"],
	["+", "Doctor"],
] as const;
const system = [
	["proxy", ":80", "ok"],
	["dns", "not routed", "str"],
	["https", "untrusted", "str"],
	["mailbox", ":1025", "ok"],
] as const;

export function TuiDemo() {
	return (
		<div className="tui" lang="en">
			<div className="tui-top">
				<span>
					<b>locdev</b> 0.18.2
				</span>
				<span>Dashboard</span>
				<span>cpu 1.1%</span>
			</div>
			<div className="tui-side">
				<ul>
					{menu.map(([glyph, name], index) => (
						<li key={name} data-active={index === 0}>
							<i>{glyph}</i>
							{name}
						</li>
					))}
				</ul>
			</div>
			<div className="tui-main">
				<div>
					<p>SITES</p>
					<ul>
						{sites.map(([name, stack, on]) => (
							<li key={name}>
								<span className={on ? "tok-ok" : "tok-dim"}>
									{on ? "●" : "○"}
								</span>
								{name}
								<em>{stack}</em>
							</li>
						))}
					</ul>
				</div>
				<div>
					<p>SYSTEM</p>
					<ul>
						{system.map(([name, value, tone]) => (
							<li key={name}>
								<span className={`tok-${tone}`}>●</span>
								{name}
								<em>{value}</em>
							</li>
						))}
						<li>
							<span className="tok-dim">·</span>
							sites<em>2 running of 4</em>
						</li>
					</ul>
				</div>
			</div>
			<div className="tui-foot">
				<b>↑↓</b> move <b>enter</b> open <b>ctrl+p</b> go to or do <b>/</b>{" "}
				filter
			</div>
		</div>
	);
}
