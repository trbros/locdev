"use client";

import { Search, X } from "lucide-react";
import { useTranslations } from "next-intl";
import { useState } from "react";
import { DocsSearchButton } from "@/components/docs/docs-search-button";
import { faqMatches } from "@/lib/faq-search";
import { type FaqEntry, FaqList } from "./faq-list";

export function FaqBrowser({
	groups,
}: {
	groups: { id: string; title: string; entries: FaqEntry[] }[];
}) {
	const t = useTranslations("FaqPage");
	const docs = useTranslations("Docs");
	const [query, setQuery] = useState("");
	const shown = groups
		.map((group) => ({
			...group,
			entries: group.entries.filter(({ question, answer }) =>
				faqMatches(question, answer, query),
			),
		}))
		.filter(({ entries }) => entries.length > 0);
	return (
		<div className="page-container">
			<div className="search-field faq-search">
				<Search size={18} aria-hidden="true" />
				<input
					type="search"
					className="site-input"
					placeholder={t("search")}
					aria-label={t("search")}
					maxLength={160}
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
						<X size={16} aria-hidden="true" />
					</button>
				)}
			</div>
			{shown.map(({ id, title, entries }) => (
				<section key={id} className="faq-group" aria-labelledby={`faq-${id}`}>
					<h2 className="section-heading" id={`faq-${id}`}>
						{title}
					</h2>
					<FaqList entries={entries} />
				</section>
			))}
			<div role="status">
				{shown.length === 0 && (
					<div className="empty-state">
						<p>{t("empty", { query })}</p>
						<p>{t("emptyBody")}</p>
						<DocsSearchButton label={docs("search")} />
					</div>
				)}
			</div>
		</div>
	);
}
