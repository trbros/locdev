"use client";

import {
	ArrowUpRight,
	Check,
	ChevronDown,
	Clock3,
	HelpCircle,
	Minus,
	Search,
	X,
} from "lucide-react";
import Image from "next/image";
import { useSearchParams } from "next/navigation";
import { useFormatter, useTranslations } from "next-intl";
import { useRef, useState } from "react";
import { ChoiceSelect } from "@/components/ui/choice-select";
import { Input } from "@/components/ui/input";
import {
	groups,
	reviewedOn,
	type Status,
	type ToolId,
	tools,
} from "@/lib/comparison-matrix";
import {
	brandImages,
	comparisonViews,
	competitors,
	matchesComparisonView,
	readComparisonLocation,
} from "@/lib/comparison-view";

const statusIcons = {
	yes: Check,
	partial: Minus,
	no: X,
	planned: Clock3,
	unknown: HelpCircle,
};

function Brand({ id, size = 24 }: { id: ToolId; size?: number }) {
	return (
		<span className="compare-brand" data-brand={id}>
			<Image
				src={brandImages[id]}
				alt=""
				width={size}
				height={size}
				unoptimized
			/>
		</span>
	);
}

/** How many of the matrix's features a tool has, by status. */
function score(id: ToolId) {
	const cells = groups.flatMap((group) =>
		group.features.map((feature) => feature.cells[id].status),
	);
	return {
		yes: cells.filter((status) => status === "yes").length,
		partial: cells.filter((status) => status === "partial").length,
		total: cells.length,
	};
}

function StatusValue({ status, name }: { status: Status; name: string }) {
	const t = useTranslations("ComparisonMatrix");
	const Icon = statusIcons[status];
	return (
		<span className="compare-status" data-status={status}>
			<Icon size={17} aria-hidden="true" />
			<span>
				<small>{name}</small>
				{t(`status.${status}`)}
			</span>
		</span>
	);
}

export function ComparisonTable() {
	return <ComparisonView search={useSearchParams().toString()} />;
}

/** The tool, view, category and search live in the address, so a comparison
 *  can be linked. */
export function ComparisonView({ search }: { search: string }) {
	const t = useTranslations("ComparisonMatrix");
	const format = useFormatter();
	const { competitor, view, category, query } = readComparisonLocation(
		new URLSearchParams(search),
	);
	const [draft, setDraft] = useState<string | null>(null);
	const input = useRef<HTMLInputElement>(null);
	const change = (patch: Record<string, string | null>, push = false) => {
		const url = new URL(window.location.href);
		for (const [key, value] of Object.entries(patch)) {
			if (value) url.searchParams.set(key, value);
			else url.searchParams.delete(key);
		}
		window.history[push ? "pushState" : "replaceState"](
			null,
			"",
			`${url.pathname}${url.search}${url.hash}`,
		);
	};
	const setQuery = (value: string) =>
		change({ q: value.slice(0, 160) || null });
	const term = query.trim().toLocaleLowerCase();
	const filtered = groups
		.filter((group) => category === "all" || category === group.id)
		.map((group) => ({
			...group,
			features: group.features.filter(
				(feature) =>
					matchesComparisonView(feature, competitor.id, view) &&
					`${t(`features.${feature.id}.label`)} ${t(`features.${feature.id}.description`)} ${t(`groups.${group.id}.title`)}`
						.toLocaleLowerCase()
						.includes(term),
			),
		}))
		.filter((group) => group.features.length);
	const count = filtered.reduce((sum, group) => sum + group.features.length, 0);
	const total = groups.reduce((sum, group) => sum + group.features.length, 0);
	const locdev = tools[0];

	return (
		<>
			<h2 className="compare-choose" id="compare-choose">
				{t("experience.choose")}
			</h2>
			<fieldset className="compare-apps" aria-labelledby="compare-choose">
				{competitors.map((tool) => (
					<button
						key={tool.id}
						type="button"
						aria-pressed={competitor.id === tool.id}
						onClick={() =>
							change({ app: tool.id === "herd" ? null : tool.id }, true)
						}
					>
						<Brand id={tool.id} />
						{tool.name}
					</button>
				))}
			</fieldset>

			<section
				id="compare-results"
				className="compare-results"
				aria-label={t("experience.pair", { name: competitor.name })}
			>
				<div className="compare-versus">
					{[locdev, competitor].map((tool) => {
						const { yes, partial } = score(tool.id);
						return (
							<div key={tool.id}>
								<Brand id={tool.id} size={44} />
								<h3>
									<a href={tool.url} target="_blank" rel="noopener noreferrer">
										{tool.name}
										<ArrowUpRight size={16} aria-hidden="true" />
									</a>
								</h3>
								<p>{t(`experience.tools.${tool.id}`)}</p>
								<div className="compare-meter" aria-hidden="true">
									<i style={{ flexGrow: yes }} data-status="yes" />
									<i style={{ flexGrow: partial }} data-status="partial" />
									<i style={{ flexGrow: total - yes - partial }} />
								</div>
								<strong>{t("experience.score", { yes, partial })}</strong>
							</div>
						);
					})}
				</div>
				<div className="compare-tools">
					<div className="search-field">
						<Search size={17} aria-hidden="true" />
						<Input
							ref={input}
							type="search"
							aria-label={t("ui.searchLabel")}
							placeholder={t("ui.search")}
							value={draft ?? query}
							onCompositionStart={(event) =>
								setDraft(event.currentTarget.value)
							}
							onCompositionEnd={(event) => {
								setDraft(null);
								setQuery(event.currentTarget.value);
							}}
							onChange={(event) => {
								if (draft !== null) setDraft(event.target.value);
								else setQuery(event.target.value);
							}}
						/>
						{(draft ?? query) && (
							<button
								type="button"
								className="icon-button"
								aria-label={t("experience.clearSearch")}
								onClick={() => {
									setDraft(null);
									setQuery("");
									input.current?.focus();
								}}
							>
								<X size={16} />
							</button>
						)}
					</div>
					<ChoiceSelect
						id="compare-category"
						label={t("experience.categoryLabel")}
						value={category ?? "all"}
						onChange={(value) =>
							change({ category: value === "all" ? null : value }, true)
						}
						options={[
							{ value: "all", label: t("experience.allCategories") },
							...groups.map((group) => ({
								value: group.id,
								label: t(`groups.${group.id}.title`),
							})),
						]}
					/>
					<fieldset
						className="segmented"
						aria-label={t("experience.filterLabel")}
					>
						{comparisonViews.map((item) => (
							<button
								key={item}
								type="button"
								aria-pressed={item === view}
								onClick={() =>
									change({ view: item === "all" ? null : item }, true)
								}
							>
								{t(`experience.views.${item}`)}
							</button>
						))}
					</fieldset>
				</div>
				<div className="compare-meta">
					<p role="status">{t("experience.resultCount", { count, total })}</p>
					<p>
						{t("ui.reviewed", {
							date: format.dateTime(new Date(`${reviewedOn}T12:00:00Z`), {
								dateStyle: "medium",
								timeZone: "UTC",
							}),
						})}
					</p>
				</div>
				<div className="compare-head" aria-hidden="true">
					<span>{t("ui.feature")}</span>
					<span>
						<Brand id="locdev" />
						LocDev
					</span>
					<span>
						<Brand id={competitor.id} />
						{competitor.name}
					</span>
				</div>
				<div key={competitor.id} className="compare-groups">
					{filtered.map((group) => (
						<section
							key={group.id}
							aria-labelledby={`compare-group-${group.id}`}
						>
							<h3 id={`compare-group-${group.id}`}>
								{t(`groups.${group.id}.title`)}
							</h3>
							<div>
								{group.features.map((feature) => (
									<details key={feature.id}>
										<summary>
											<span className="compare-name">
												<strong>
													{t(`features.${feature.id}.label`)}
													<ChevronDown size={15} aria-hidden="true" />
												</strong>
												<span>{t(`features.${feature.id}.description`)}</span>
											</span>
											<StatusValue
												status={feature.cells.locdev.status}
												name="LocDev"
											/>
											<StatusValue
												status={feature.cells[competitor.id].status}
												name={competitor.name}
											/>
										</summary>
										<div className="compare-detail">
											{[locdev, competitor].map((tool) => (
												<div key={tool.id}>
													<h4>
														<Brand id={tool.id} />
														{tool.name}
													</h4>
													{t.has(
														`notes.${group.id}.${feature.id}.${tool.id}`,
													) && (
														<p>
															{t(`notes.${group.id}.${feature.id}.${tool.id}`)}
														</p>
													)}
													<a
														className="text-link"
														href={feature.cells[tool.id].source}
														target="_blank"
														rel="noopener noreferrer"
													>
														{t("experience.checkSource")}
														<ArrowUpRight size={13} aria-hidden="true" />
													</a>
												</div>
											))}
										</div>
									</details>
								))}
							</div>
						</section>
					))}
				</div>
				{count === 0 && (
					<div className="empty-state">
						<Search size={25} aria-hidden="true" />
						<h3 className="sub-heading">{t("ui.empty")}</h3>
						<p>{t("experience.emptyHelp")}</p>
						<button
							type="button"
							className="btn-outline"
							onClick={() => {
								setDraft(null);
								change({ q: null, view: null, category: null });
							}}
						>
							{t("experience.reset")}
						</button>
					</div>
				)}
				<div className="compare-legend">
					{(Object.keys(statusIcons) as Status[]).map((status) => {
						const Icon = statusIcons[status];
						return (
							<span key={status} data-status={status}>
								<Icon size={14} aria-hidden="true" />
								{t(`status.${status}`)}
							</span>
						);
					})}
				</div>
				<p className="compare-note">{t("experience.filterNote")}</p>
			</section>
		</>
	);
}
