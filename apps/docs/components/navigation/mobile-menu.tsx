"use client";

import { Dialog } from "@base-ui/react/dialog";
import { ArrowUpRight, ChevronDown, Download, X } from "lucide-react";
import { useTranslations } from "next-intl";
import { useEffect, useState } from "react";
import { GitHub } from "@/components/system-icons";
import { Link } from "@/i18n/navigation";
import { docsMenuGuides, helpMenu, productMenu } from "@/lib/navigation";
import { githubRepo } from "@/lib/repository";
import { route } from "@/lib/routes.generated";
import { type GuideTitles, useActivePath } from "./main-menu";
import { LocaleSwitcher, ThemeSwitch } from "./site-controls";

/** Full-height sheet for small screens, with the same pages as the header. */
export function MobileMenu({ guides }: { guides: GuideTitles }) {
	const t = useTranslations("Nav");
	const m = useTranslations("MegaMenu");
	const active = useActivePath();
	const [open, setOpen] = useState(false);
	const close = () => setOpen(false);
	useEffect(() => {
		const desktop = window.matchMedia("(min-width: 1024px)");
		const onChange = () => desktop.matches && setOpen(false);
		desktop.addEventListener("change", onChange);
		return () => desktop.removeEventListener("change", onChange);
	}, []);
	const item = (href: string, label: string) => (
		<li key={href}>
			<Link
				href={href}
				onClick={close}
				aria-current={active(href) ? "page" : undefined}
			>
				{label}
			</Link>
		</li>
	);
	return (
		<Dialog.Root open={open} onOpenChange={setOpen}>
			<Dialog.Trigger
				className="icon-button header-menu-trigger"
				aria-label={t("menu")}
			>
				<svg
					width="20"
					height="20"
					viewBox="0 0 24 24"
					fill="none"
					stroke="currentColor"
					strokeWidth="1.7"
					strokeLinecap="round"
					aria-hidden="true"
				>
					<path d="M3 8h18M3 16h18" />
				</svg>
			</Dialog.Trigger>
			<Dialog.Portal>
				<Dialog.Popup className="mobile-menu">
					<div className="mobile-menu-top">
						<Dialog.Title>{t("mainNav")}</Dialog.Title>
						<Dialog.Close className="icon-button" aria-label={t("close")}>
							<X size={20} />
						</Dialog.Close>
					</div>
					<nav className="mobile-menu-scroll" aria-label={t("mobileNav")}>
						<ul className="mobile-menu-main">
							{item("/features", t("features"))}
							{item("/stacks", t("stacks"))}
							{item(route("docs"), t("docs"))}
							{item("/changelog", t("changelog"))}
						</ul>
						{productMenu.map((group) => (
							<details key={group.key}>
								<summary>
									{m(`groups.${group.key}`)}
									<ChevronDown size={17} aria-hidden="true" />
								</summary>
								<ul>
									{group.items
										.filter(({ path }) => path !== "/features")
										.map(({ path, key }) => item(path, t(key)))}
								</ul>
							</details>
						))}
						<details>
							<summary>
								{m("groups.guides")}
								<ChevronDown size={17} aria-hidden="true" />
							</summary>
							<ul>
								{docsMenuGuides.map((slug) =>
									item(route("docs.$slug", { slug }), guides[slug]),
								)}
							</ul>
						</details>
						<details>
							<summary>
								{m("groups.help")}
								<ChevronDown size={17} aria-hidden="true" />
							</summary>
							<ul>{helpMenu.map(({ path, key }) => item(path, t(key)))}</ul>
						</details>
					</nav>
					<div className="mobile-menu-bottom">
						<Link href="/download" onClick={close} className="btn-ember">
							<Download size={17} />
							{t("installApp")}
						</Link>
						<div>
							<a
								href={githubRepo}
								target="_blank"
								rel="noopener noreferrer"
								className="mobile-menu-github"
							>
								<GitHub className="size-[18px]" aria-hidden="true" />
								GitHub
								<ArrowUpRight size={14} aria-hidden="true" />
							</a>
							<span>
								<LocaleSwitcher />
								<ThemeSwitch />
							</span>
						</div>
					</div>
				</Dialog.Popup>
			</Dialog.Portal>
		</Dialog.Root>
	);
}
