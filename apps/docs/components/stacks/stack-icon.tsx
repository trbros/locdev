import Image from "next/image";
import type { Stack } from "@/lib/stacks";
import { cn } from "@/lib/utils";

/** A stack's logo, drawn for the page's theme (app/stack-icons). */
export function StackIcon({
	stack,
	className = "size-6",
}: {
	stack: Stack;
	className?: string;
}) {
	return (
		<span className={cn("stack-icon", className)} aria-hidden="true">
			{(["light", "dark"] as const).map((theme) => (
				<Image
					key={theme}
					src={`/stack-icons/${stack.icon.toLowerCase()}-${theme}.svg`}
					alt=""
					width={40}
					height={40}
					unoptimized
					className={`size-full object-contain shot-${theme}`}
				/>
			))}
		</span>
	);
}
