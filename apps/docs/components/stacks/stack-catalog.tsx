"use client";

import { ChevronRight, Search, X } from "lucide-react";
import { useSearchParams } from "next/navigation";
import { useTranslations } from "next-intl";
import { useMemo } from "react";
import { Dialog, DialogTrigger } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { readStackLocation, stackLocationHref } from "@/lib/stack-links";
import {
	frameworkRequestUrl,
	type StackCategory,
	type StackSupport,
	stacks,
} from "@/lib/stacks";
import { StackIcon } from "./stack-icon";
import { StackWorkflowDialog } from "./stack-workflow-dialog";

const categories: StackCategory[] = [
	"frontend",
	"backend",
	"runtime",
	"tooling",
];

function changeLocation(patch: Record<string, string | null>, push = false) {
	const href = stackLocationHref(
		window.location.pathname,
		new URLSearchParams(window.location.search),
		patch,
	);
	if (push) window.history.pushState(null, "", href);
	else window.history.replaceState(null, "", href);
}

export function StackCatalog() {
	return <StackCatalogView search={useSearchParams().toString()} />;
}

/** The search, filter and open stack live in the address, so they can be
 *  linked and survive a reload. */
export function StackCatalogView({ search }: { search: string }) {
	const t = useTranslations("Stacks");
	const { index, filter, query, open } = useMemo(
		() => readStackLocation(new URLSearchParams(search)),
		[search],
	);
	const setQuery = (value: string) =>
		changeLocation({ q: value.slice(0, 160) || null });
	const setFilter = (value: StackSupport | "all") =>
		changeLocation({ filter: value === "all" ? null : value }, true);
	const results = stacks.filter(
		(stack) =>
			(filter === "all" || stack.support === filter) &&
			`${stack.name} ${stack.icon} ${t(`categories.${stack.category}`)}`
				.toLocaleLowerCase()
				.includes(query.trim().toLocaleLowerCase()),
	);
	return (
		<Dialog
			open={open}
			onOpenChange={(next) => {
				if (!next) changeLocation({ workflow: "0" });
			}}
		>
			<div className="catalog-tools">
				<div className="search-field">
					<Search size={17} aria-hidden="true" />
					<Input
						type="search"
						aria-label={t("search")}
						placeholder={t("search")}
						value={query}
						onChange={(event) => setQuery(event.target.value)}
					/>
					{query && (
						<button
							type="button"
							className="icon-button"
							aria-label={t("clear")}
							onClick={() => setQuery("")}
						>
							<X size={16} />
						</button>
					)}
				</div>
				<fieldset className="segmented" aria-label={t("filterLabel")}>
					{(["all", "detected", "script", "custom"] as const).map((value) => (
						<button
							key={value}
							type="button"
							aria-pressed={value === filter}
							onClick={() => setFilter(value)}
						>
							{t(value === "all" ? "all" : `support.${value}`)}
							<small>
								{value === "all"
									? stacks.length
									: stacks.filter((stack) => stack.support === value).length}
							</small>
						</button>
					))}
				</fieldset>
			</div>
			<p className="catalog-note">{t("supportNote")}</p>
			<p className="sr-only" role="status">
				{t("count", { count: results.length })}
			</p>
			{categories.map((category) => {
				const items = results.filter((stack) => stack.category === category);
				return (
					items.length > 0 && (
						<section
							key={category}
							className="catalog-group"
							aria-labelledby={`stacks-${category}`}
						>
							<h2 className="sub-heading" id={`stacks-${category}`}>
								{t(`categories.${category}`)}
							</h2>
							<ul>
								{items.map((stack) => (
									<li key={stack.id}>
										<DialogTrigger
											className="catalog-row"
											onClick={() =>
												changeLocation({ stack: stack.id, workflow: "1" }, true)
											}
										>
											<StackIcon stack={stack} className="size-7" />
											<strong>{stack.name}</strong>
											<code>{stack.commands.run ?? t("projectServer")}</code>
											<span data-support={stack.support}>
												{t(`support.${stack.support}`)}
											</span>
											<ChevronRight size={17} aria-hidden="true" />
										</DialogTrigger>
									</li>
								))}
							</ul>
						</section>
					)
				);
			})}
			{results.length === 0 && (
				<div className="empty-state">
					<Search size={24} aria-hidden="true" />
					<h2 className="sub-heading">{t("emptyTitle")}</h2>
					<p>{t("emptyBody")}</p>
					<div className="actions">
						<button
							type="button"
							className="btn-outline"
							onClick={() => changeLocation({ q: null, filter: null })}
						>
							{t("reset")}
						</button>
						<a
							className="btn-outline"
							href={frameworkRequestUrl(query.trim() || undefined)}
							target="_blank"
							rel="noopener noreferrer"
						>
							{t("request")}
						</a>
					</div>
				</div>
			)}
			<p className="catalog-note catalog-foot">{t("scopeNote")}</p>
			<StackWorkflowDialog stack={stacks[index]} />
		</Dialog>
	);
}
