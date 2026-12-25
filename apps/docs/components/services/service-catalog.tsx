"use client";

import { ArrowUpRight, ChevronRight, Search, X } from "lucide-react";
import { useTranslations } from "next-intl";
import { useState } from "react";
import { ChoiceSelect } from "@/components/ui/choice-select";
import {
	Dialog,
	DialogContent,
	DialogDescription,
	DialogTitle,
	DialogTrigger,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import {
	getStackServices,
	locdevSupport,
	type ServiceCategory,
	serviceRequestUrl,
	services,
} from "@/lib/stack-services";
import { stacks } from "@/lib/stacks";
import { ServiceDetails } from "./service-details";
import { ServiceIcon } from "./service-icon";

const categories: ServiceCategory[] = [
	"database",
	"background",
	"realtime",
	"tooling",
];

export function ServiceCatalog() {
	const t = useTranslations("Services");
	const [query, setQuery] = useState("");
	const [category, setCategory] = useState<ServiceCategory | "all">("all");
	const [stackId, setStackId] = useState("all");
	const [selected, setSelected] = useState(services[0]);
	const stack = stacks.find((item) => item.id === stackId);
	const results = (stack ? getStackServices(stack.id) : services).filter(
		(service) =>
			(category === "all" || service.category === category) &&
			`${service.name} ${service.requires}`
				.toLocaleLowerCase()
				.includes(query.trim().toLocaleLowerCase()),
	);
	const related = stacks.filter((item) =>
		getStackServices(item.id).some((service) => service.id === selected.id),
	);
	return (
		<Dialog>
			<h2 className="section-heading">{t("directoryTitle")}</h2>
			<p className="catalog-note">{t("scope")}</p>
			<div className="catalog-tools">
				<div className="search-field">
					<Search size={17} aria-hidden="true" />
					<Input
						type="search"
						value={query}
						onChange={(event) => setQuery(event.target.value)}
						aria-label={t("search")}
						placeholder={t("search")}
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
				<ChoiceSelect
					id="service-stack"
					label={t("select")}
					value={stackId}
					onChange={setStackId}
					options={[
						{ value: "all", label: t("allStacks") },
						...stacks.map((item) => ({ value: item.id, label: item.name })),
					]}
				/>
				<fieldset className="segmented" aria-label={t("filterLabel")}>
					{(["all", ...categories] as const).map((value) => (
						<button
							key={value}
							type="button"
							aria-pressed={category === value}
							onClick={() => setCategory(value)}
						>
							{t(value === "all" ? "all" : `categories.${value}`)}
						</button>
					))}
				</fieldset>
			</div>
			<p className="sr-only" role="status">
				{t("count", { count: results.length })}
			</p>
			{categories.map((group) => {
				const items = results.filter((service) => service.category === group);
				return (
					items.length > 0 && (
						<section
							key={group}
							className="catalog-group"
							aria-labelledby={`services-${group}`}
						>
							<h3 className="sub-heading" id={`services-${group}`}>
								{t(`categories.${group}`)}
							</h3>
							<ul>
								{items.map((service) => {
									const support = locdevSupport(service.id);
									return (
										<li key={service.id}>
											<DialogTrigger
												className="catalog-row"
												onClick={() => setSelected(service)}
											>
												<ServiceIcon service={service} />
												<strong>{service.name}</strong>
												<em>{t(`support.${support}`)}</em>
												<span
													data-support={
														support === "proposed" ? "planned" : "detected"
													}
												>
													{t(`supportShort.${support}`)}
												</span>
												<ChevronRight size={17} aria-hidden="true" />
											</DialogTrigger>
										</li>
									);
								})}
							</ul>
						</section>
					)
				);
			})}
			{!results.length && (
				<div className="empty-state">
					<Search size={24} aria-hidden="true" />
					<h3 className="sub-heading">{t("empty")}</h3>
					<button
						type="button"
						className="btn-outline"
						onClick={() => {
							setQuery("");
							setCategory("all");
							setStackId("all");
						}}
					>
						{t("reset")}
					</button>
				</div>
			)}
			<p className="catalog-note catalog-foot">{t("logoNote")}</p>
			<DialogContent className="detail-dialog" closeLabel={t("close")}>
				<header>
					<ServiceIcon service={selected} />
					<div>
						<DialogTitle className="sub-heading">{selected.name}</DialogTitle>
						<p>{t(`support.${locdevSupport(selected.id)}`)}</p>
					</div>
				</header>
				<DialogDescription>
					{t(`categories.${selected.category}`)} · {t(`modes.${selected.mode}`)}
				</DialogDescription>
				<ServiceDetails service={selected} />
				{related.length > 0 && (
					<section>
						<h3>{t("relatedStacks")}</h3>
						<p>{related.map((item) => item.name).join(", ")}</p>
					</section>
				)}
				<footer>
					<a
						href={selected.docs}
						className="btn-outline small"
						target="_blank"
						rel="noopener noreferrer"
					>
						{t("docs")}
						<ArrowUpRight size={16} aria-hidden="true" />
					</a>
					{locdevSupport(selected.id) === "proposed" && (
						<a
							className="btn-outline small"
							href={serviceRequestUrl(selected.name)}
							target="_blank"
							rel="noopener noreferrer"
						>
							{t("request")}
							<ArrowUpRight size={16} aria-hidden="true" />
						</a>
					)}
				</footer>
			</DialogContent>
		</Dialog>
	);
}
