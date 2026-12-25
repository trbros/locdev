"use client";

import { Dialog } from "@base-ui/react/dialog";
import { Maximize, X } from "lucide-react";
import Image from "next/image";
import { useTranslations } from "next-intl";
import type { ReactNode } from "react";
import { cn } from "@/lib/utils";

export type Shot = { dark: string; light: string; alt: string };

/** Both themes of a capture; CSS shows one, and the hidden one, being lazy,
 *  never downloads. */
export function ShotImages({
	shot,
	sizes,
	urgent = false,
	className,
}: {
	shot: Shot;
	sizes: string;
	urgent?: boolean;
	className?: string;
}) {
	return (["dark", "light"] as const).map((theme) => (
		<Image
			key={theme}
			src={shot[theme]}
			alt={shot.alt}
			width={1920}
			height={1200}
			sizes={sizes}
			loading="lazy"
			fetchPriority={urgent ? "high" : undefined}
			className={cn(`shot-${theme}`, className)}
		/>
	));
}

/** A framed capture that opens full size. */
export function ZoomableShot({
	shot,
	children,
	className,
	sizes = "(max-width: 768px) 92vw, 760px",
}: {
	shot: Shot;
	children?: ReactNode;
	className?: string;
	sizes?: string;
}) {
	const t = useTranslations("Shots");
	return (
		<Dialog.Root>
			<Dialog.Trigger
				className={cn("shot-frame", className)}
				aria-label={`${t("zoom")}: ${shot.alt}`}
			>
				{children ?? <ShotImages shot={shot} sizes={sizes} />}
				<span className="shot-expand" aria-hidden="true">
					<Maximize size={17} />
				</span>
			</Dialog.Trigger>
			<Dialog.Portal>
				<Dialog.Backdrop data-slot="dialog-overlay" className="fixed inset-0" />
				<Dialog.Popup data-slot="dialog-content" className="shot-dialog">
					<Dialog.Title className="sr-only">{shot.alt}</Dialog.Title>
					<div className="shot-dialog-scroll">
						<ShotImages shot={shot} sizes="(max-width: 1100px) 1100px, 96vw" />
					</div>
					<Dialog.Close className="shot-dialog-close" aria-label={t("close")}>
						<X size={18} />
					</Dialog.Close>
				</Dialog.Popup>
			</Dialog.Portal>
		</Dialog.Root>
	);
}
