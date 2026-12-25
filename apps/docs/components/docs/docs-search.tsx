"use client";

import { ArrowUpRight, BookOpen, Search, X } from "lucide-react";
import { useLocale, useTranslations } from "next-intl";
import { useTopLoader } from "nextjs-toploader";
import { useCallback, useEffect, useRef, useState } from "react";
import {
	Command,
	CommandEmpty,
	CommandGroup,
	CommandInput,
	CommandItem,
	CommandList,
} from "@/components/ui/command";
import {
	Dialog,
	DialogClose,
	DialogContent,
	DialogDescription,
	DialogTitle,
	DialogTrigger,
} from "@/components/ui/dialog";
import { usePathname, useRouter } from "@/i18n/navigation";
import { type DocSearchEntry, normalizeSearch } from "@/lib/docs-search";

const cache = new Map<string, DocSearchEntry[]>();

const openEvent = "locdev:search";
/** Opens the search from anywhere on the page. */
export const openSearch = () => window.dispatchEvent(new Event(openEvent));

/** How well an entry answers the search: the page or section named exactly so,
 *  then titles starting with it, titles holding it, and any other mention. */
function rank(entry: DocSearchEntry, wanted: string) {
	const section = entry.href.includes("#");
	const title = normalizeSearch(entry.title);
	if (title === wanted) return section ? 5 : 6;
	if (title.startsWith(wanted)) return section ? 3 : 4;
	if (title.includes(wanted)) return 2;
	const rest = `${entry.page} ${section ? "" : entry.description} ${entry.id}`;
	return normalizeSearch(rest).includes(wanted) ? 1 : 0;
}

/** The groups to list, both they and their entries best match first. */
function results(entries: DocSearchEntry[], query: string) {
	const wanted = normalizeSearch(query.trim());
	const ranked = wanted
		? entries
				.map((entry) => ({ entry, score: rank(entry, wanted) }))
				.filter(({ score }) => score > 0)
				.sort((a, b) => b.score - a.score)
				.map(({ entry }) => entry)
		: entries.filter((entry) => !entry.href.includes("#"));
	const groups = new Map<string, DocSearchEntry[]>();
	for (const entry of ranked)
		groups.set(entry.group, [...(groups.get(entry.group) ?? []), entry]);
	return [...groups];
}

export function DocsSearch() {
	const locale = useLocale();
	const t = useTranslations("DocsSearch");
	const router = useRouter();
	const pathname = usePathname();
	const loader = useTopLoader();
	const [open, setOpen] = useState(false);
	const [query, setQuery] = useState("");
	const [mac, setMac] = useState(false);
	const [entries, setEntries] = useState<DocSearchEntry[]>(
		() => cache.get(locale) ?? [],
	);
	const [status, setStatus] = useState<"idle" | "loading" | "error">("idle");
	const input = useRef<HTMLInputElement>(null);
	const load = useCallback(async () => {
		if (cache.has(locale)) return;
		setStatus("loading");
		try {
			const response = await fetch(`/search-index/${locale}.json`);
			if (!response.ok) throw new Error(String(response.status));
			const list: DocSearchEntry[] = await response.json();
			cache.set(locale, list);
			setEntries(list);
			setStatus("idle");
		} catch {
			setStatus("error");
		}
	}, [locale]);
	useEffect(() => {
		if (open) void load();
	}, [open, load]);
	useEffect(() => {
		setMac(/mac|iphone|ipad/i.test(navigator.platform));
		function shortcut(event: KeyboardEvent) {
			if (
				event.isComposing ||
				event.key.toLowerCase() !== "k" ||
				!(event.metaKey || event.ctrlKey)
			)
				return;
			event.preventDefault();
			setOpen((value) => !value);
		}
		const show = () => setOpen(true);
		window.addEventListener("keydown", shortcut);
		window.addEventListener(openEvent, show);
		return () => {
			window.removeEventListener("keydown", shortcut);
			window.removeEventListener(openEvent, show);
		};
	}, []);
	function changeOpen(value: boolean) {
		setOpen(value);
		if (!value) setQuery("");
	}
	return (
		<Dialog open={open} onOpenChange={changeOpen}>
			<DialogTrigger className="search-trigger">
				<Search size={16} aria-hidden="true" />
				<span>{t("short")}</span>
				<kbd>{mac ? "⌘K" : "Ctrl K"}</kbd>
			</DialogTrigger>
			<DialogContent className="docs-search-dialog" showCloseButton={false}>
				<DialogTitle className="sr-only">{t("title")}</DialogTitle>
				<DialogDescription className="sr-only">
					{t("description")}
				</DialogDescription>
				<Command label={t("title")} shouldFilter={false}>
					<div className="docs-search-input-row">
						<CommandInput
							ref={input}
							value={query}
							onValueChange={setQuery}
							placeholder={t("placeholder")}
							aria-label={t("title")}
						/>
						{query && (
							<button
								type="button"
								className="icon-button"
								aria-label={t("clear")}
								onClick={() => {
									setQuery("");
									input.current?.focus();
								}}
							>
								<X size={16} />
							</button>
						)}
						<DialogClose className="icon-button" aria-label={t("close")}>
							<X size={16} />
						</DialogClose>
					</div>
					<CommandList>
						{status === "idle" ? (
							<CommandEmpty>{t("empty")}</CommandEmpty>
						) : (
							<div className="docs-search-status" role="status">
								{t(status)}
								{status === "error" && (
									<button type="button" className="text-link" onClick={load}>
										{t("retry")}
									</button>
								)}
							</div>
						)}
						{results(entries, query).map(([group, found]) => (
							<CommandGroup heading={group} key={group}>
								{found.map((entry) => (
									<CommandItem
										key={entry.id}
										value={entry.id}
										onSelect={() => {
											changeOpen(false);
											if (entry.href.split("#")[0] !== pathname) loader.start();
											router.push(entry.href);
										}}
									>
										<BookOpen size={16} />
										<span className="search-result-copy">
											<strong>{entry.title}</strong>
											<small>
												{entry.href.includes("#")
													? entry.page
													: entry.description}
											</small>
										</span>
										<ArrowUpRight size={14} />
									</CommandItem>
								))}
							</CommandGroup>
						))}
					</CommandList>
				</Command>
				<p className="docs-search-footer">{t("hint")}</p>
			</DialogContent>
		</Dialog>
	);
}
