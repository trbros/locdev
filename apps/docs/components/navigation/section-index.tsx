"use client";

import { useEffect, useState } from "react";
import { cn } from "@/lib/utils";

export type IndexItem = { id: string; label: string; depth?: number };

/** Links to a page's own sections, marking the one being read. */
export function SectionIndex({
	label,
	items,
	className,
}: {
	label: string;
	items: IndexItem[];
	className?: string;
}) {
	const [active, setActive] = useState(items[0]?.id);
	useEffect(() => {
		const sections = items
			.map(({ id }) => document.getElementById(id))
			.filter((item) => item !== null);
		let frame = 0;
		const update = () => {
			frame = 0;
			const atEnd =
				window.innerHeight + window.scrollY >=
				document.documentElement.scrollHeight - 4;
			const passed = sections.filter(
				(section) => section.getBoundingClientRect().top <= 160,
			);
			const current = atEnd ? sections.at(-1) : (passed.at(-1) ?? sections[0]);
			if (current) setActive(current.id);
		};
		const schedule = () => {
			frame ||= requestAnimationFrame(update);
		};
		update();
		window.addEventListener("scroll", schedule, { passive: true });
		window.addEventListener("resize", schedule, { passive: true });
		return () => {
			cancelAnimationFrame(frame);
			window.removeEventListener("scroll", schedule);
			window.removeEventListener("resize", schedule);
		};
	}, [items]);
	return (
		<nav className={cn("section-index", className)} aria-label={label}>
			<ul>
				{items.map(({ id, label: name, depth = 0 }) => (
					<li key={id} data-depth={depth}>
						<a
							href={`#${id}`}
							aria-current={active === id ? "location" : undefined}
						>
							{name}
						</a>
					</li>
				))}
			</ul>
		</nav>
	);
}
