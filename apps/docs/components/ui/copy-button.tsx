"use client";

import { Check, Copy } from "lucide-react";
import { useTranslations } from "next-intl";
import { useEffect, useState } from "react";
import { cn } from "@/lib/utils";

export function CopyButton({
	value,
	label,
	className,
	showLabel = false,
}: {
	value: string;
	/** What is copied; defaults to "Copy code". */
	label?: string;
	className?: string;
	showLabel?: boolean;
}) {
	const t = useTranslations("DocCode");
	const [state, setState] = useState<"idle" | "copied" | "copyFailed">("idle");
	useEffect(() => {
		if (state === "idle") return;
		const timer = window.setTimeout(() => setState("idle"), 2000);
		return () => window.clearTimeout(timer);
	}, [state]);
	return (
		<button
			type="button"
			className={cn(showLabel ? "copy-button" : "icon-button", className)}
			aria-label={label ?? t("copy")}
			onClick={async () => {
				try {
					await navigator.clipboard.writeText(value);
					setState("copied");
				} catch {
					setState("copyFailed");
				}
			}}
		>
			{state === "copied" ? (
				<Check size={15} className="text-success" />
			) : (
				<Copy size={15} />
			)}
			{showLabel && (state === "idle" ? t("copy") : t(state))}
			<span className="sr-only" role="status">
				{state === "idle" ? "" : t(state)}
			</span>
		</button>
	);
}
