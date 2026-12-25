"use client";

import { NavigationMenu } from "@base-ui/react/navigation-menu";
import { ArrowRight, ChevronDown } from "lucide-react";
import { useTranslations } from "next-intl";
import { Link, usePathname } from "@/i18n/navigation";
import type { DocSlug } from "@/lib/docs-labels";
import { docsMenuGuides, helpMenu, productMenu } from "@/lib/navigation";
import { route } from "@/lib/routes.generated";

export type GuideTitles = Record<(typeof docsMenuGuides)[number], string>;

export function useActivePath() {
	const pathname = usePathname();
	return (path: string) =>
		pathname === path || (path !== "/" && pathname.startsWith(`${path}/`));
}

/** Header navigation: two hover/keyboard panels and three direct links. */
export function MainMenu({
	guides,
	version,
}: {
	guides: GuideTitles;
	version: string;
}) {
	const t = useTranslations("Nav");
	const m = useTranslations("MegaMenu");
	const active = useActivePath();
	const direct = (path: string, label: string) => (
		<NavigationMenu.Item>
			<NavigationMenu.Link
				closeOnClick
				className="nav-link"
				active={active(path)}
				render={<Link href={path} />}
			>
				{label}
			</NavigationMenu.Link>
		</NavigationMenu.Item>
	);
	const productActive = productMenu
		.flatMap((group) => group.items.map((item) => item.path))
		.some((path) => path !== "/features" && active(path));
	return (
		<NavigationMenu.Root className="main-menu" aria-label={t("mainNav")}>
			<NavigationMenu.List className="main-menu-list">
				<NavigationMenu.Item>
					<NavigationMenu.Trigger
						className="nav-link"
						data-current={productActive || undefined}
					>
						{t("product")}
						<NavigationMenu.Icon className="nav-chevron">
							<ChevronDown size={14} />
						</NavigationMenu.Icon>
					</NavigationMenu.Trigger>
					<NavigationMenu.Content className="menu-panel menu-product">
						{productMenu.map((group) => (
							<div key={group.key}>
								<p className="menu-heading">{m(`groups.${group.key}`)}</p>
								<ul>
									{group.items.map((item) => (
										<li key={item.key}>
											<NavigationMenu.Link
												closeOnClick
												className="menu-link"
												active={active(item.path)}
												render={<Link href={item.path} />}
											>
												<strong>{t(item.key)}</strong>
												{group.key !== "project" && (
													<small>
														{m(
															`descriptions.${item.key as Exclude<typeof item.key, "about" | "contribute" | "donate" | "contact">}`,
														)}
													</small>
												)}
											</NavigationMenu.Link>
										</li>
									))}
								</ul>
							</div>
						))}
						<div className="menu-release">
							<p>
								<span className="led led-green" />
								{t("latest")} <b>{version}</b>
							</p>
							<span>{t("latestBody")}</span>
							<NavigationMenu.Link
								closeOnClick
								className="text-link"
								render={<Link href="/changelog" />}
							>
								{t("whatsNew")}
								<ArrowRight size={14} />
							</NavigationMenu.Link>
						</div>
					</NavigationMenu.Content>
				</NavigationMenu.Item>
				{direct("/features", t("features"))}
				{direct("/stacks", t("stacks"))}
				<NavigationMenu.Item>
					<NavigationMenu.Trigger
						className="nav-link"
						data-current={active(route("docs")) || undefined}
					>
						{t("docs")}
						<NavigationMenu.Icon className="nav-chevron">
							<ChevronDown size={14} />
						</NavigationMenu.Icon>
					</NavigationMenu.Trigger>
					<NavigationMenu.Content className="menu-panel menu-docs">
						<div>
							<p className="menu-heading">{m("groups.guides")}</p>
							<ul>
								{docsMenuGuides.map((slug) => (
									<li key={slug}>
										<NavigationMenu.Link
											closeOnClick
											className="menu-link compact"
											render={
												<Link
													href={route("docs.$slug", {
														slug: slug satisfies DocSlug,
													})}
												/>
											}
										>
											<strong>{guides[slug]}</strong>
										</NavigationMenu.Link>
									</li>
								))}
							</ul>
						</div>
						<div>
							<p className="menu-heading">{m("groups.help")}</p>
							<ul>
								{helpMenu.map((item) => (
									<li key={item.key}>
										<NavigationMenu.Link
											closeOnClick
											className="menu-link compact"
											active={active(item.path)}
											render={<Link href={item.path} />}
										>
											<strong>{t(item.key)}</strong>
										</NavigationMenu.Link>
									</li>
								))}
							</ul>
							<NavigationMenu.Link
								closeOnClick
								className="text-link menu-all"
								render={<Link href={route("docs")} />}
							>
								{t("docsHome")}
								<ArrowRight size={14} />
							</NavigationMenu.Link>
						</div>
					</NavigationMenu.Content>
				</NavigationMenu.Item>
				{direct("/changelog", t("changelog"))}
			</NavigationMenu.List>
			<NavigationMenu.Portal>
				<NavigationMenu.Positioner
					className="menu-positioner"
					sideOffset={14}
					collisionPadding={20}
				>
					<NavigationMenu.Popup className="menu-popup">
						<NavigationMenu.Viewport className="menu-viewport" />
					</NavigationMenu.Popup>
				</NavigationMenu.Positioner>
			</NavigationMenu.Portal>
		</NavigationMenu.Root>
	);
}
