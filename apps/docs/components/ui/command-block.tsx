import { CopyButton } from "./copy-button";

/** A command or a few, with the program's name standing out and one copy
 *  button for all of them. */
export function CommandBlock({ command }: { command: string }) {
	return (
		<div className="command-line">
			{/* biome-ignore lint/a11y/noNoninteractiveTabindex: a scrollable region must be reachable by keyboard */}
			<pre tabIndex={0}>
				<code>
					{command.split("\n").map((line, index, lines) => {
						const end = line.search(/\s|$/);
						return (
							<span key={`${index}-${line}`}>
								<b>{line.slice(0, end)}</b>
								{line.slice(end)}
								{index < lines.length - 1 && "\n"}
							</span>
						);
					})}
				</code>
			</pre>
			<CopyButton value={command} />
		</div>
	);
}
