"use client";

import {
	Activity,
	ArrowRight,
	Bug,
	Database,
	Globe,
	Inbox,
	Layers,
	Server,
} from "lucide-react";
import { useTranslations } from "next-intl";
import { useEffect, useRef, useState } from "react";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Link } from "@/i18n/navigation";
import { route } from "@/lib/routes.generated";
import { type Shot, ShotImages, ZoomableShot } from "./zoomable-shot";

const screens = [
	{ id: "sites", icon: Globe, doc: "sites" },
	{ id: "runtimes", icon: Layers, doc: "runtimes" },
	{ id: "services", icon: Server, doc: "services" },
	{ id: "database", icon: Database, doc: "database" },
	{ id: "debug", icon: Bug, doc: "debug-center" },
	{ id: "mailbox", icon: Inbox, doc: "mailbox" },
	{ id: "doctor", icon: Activity, doc: "doctor" },
] as const;
export type ScreenId = (typeof screens)[number]["id"];

/** The app's real screens behind tabs. A screen's image is requested when its
 *  tab is opened (or about to be: hover, focus), not on page load. */
export function AppShowcase({
	shots,
	sizes,
}: {
	shots: Record<ScreenId, Shot>;
	sizes: string;
}) {
	const t = useTranslations("Shots");
	const [active, setActive] = useState<ScreenId>("sites");
	const [ready, setReady] = useState<ScreenId[]>(["sites"]);
	const list = useRef<HTMLDivElement>(null);
	const prepare = (id: ScreenId) =>
		setReady((ids) => (ids.includes(id) ? ids : [...ids, id]));
	useEffect(() => {
		// Keep the chosen tab in view where the row scrolls (small screens).
		const row = list.current;
		const tab = row?.querySelector<HTMLElement>(`[data-screen="${active}"]`);
		if (row && tab)
			row.scrollTo({
				left: tab.offsetLeft - (row.clientWidth - tab.clientWidth) / 2,
				behavior: "smooth",
			});
	}, [active]);
	return (
		<Tabs
			value={active}
			onValueChange={(value) => {
				prepare(value as ScreenId);
				setActive(value as ScreenId);
			}}
			className="showcase"
		>
			<TabsList
				ref={list}
				className="segmented showcase-tabs"
				aria-label={t("tabs")}
				activateOnFocus
			>
				{screens.map(({ id, icon: Icon }) => (
					<TabsTrigger
						key={id}
						value={id}
						data-screen={id}
						onPointerEnter={() => prepare(id)}
					>
						<Icon aria-hidden="true" />
						{t(`${id}.name`)}
					</TabsTrigger>
				))}
			</TabsList>
			<div data-wave-anchor>
				<ZoomableShot shot={shots[active]} className="showcase-frame">
					<span className="showcase-stack">
						{ready.map((id) => (
							<span
								key={id}
								data-shown={id === active}
								aria-hidden={id !== active}
							>
								<ShotImages
									shot={shots[id]}
									sizes={sizes}
									urgent={id === "sites"}
								/>
							</span>
						))}
					</span>
				</ZoomableShot>
			</div>
			{screens.map(({ id, doc }) => (
				<TabsContent key={id} value={id} className="showcase-caption">
					<p>{t(`${id}.body`)}</p>
					<Link
						href={route("docs.$slug", { slug: doc })}
						className="text-link"
						aria-label={`${t("learn")}: ${t(`${id}.name`)}`}
					>
						{t("learn")}
						<ArrowRight size={15} aria-hidden="true" />
					</Link>
				</TabsContent>
			))}
		</Tabs>
	);
}
