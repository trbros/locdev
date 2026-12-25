"use client";

import { ChevronDown } from "lucide-react";
import { useTranslations } from "next-intl";
import { useDeferredValue, useState } from "react";

type Package = {
	name: string;
	version: string;
	license: string | null;
	url: string | null;
};
type Packages = { rust: Package[]; npm: Package[] };

let request: Promise<Packages> | undefined;
/** One request for both lists; a failed one is forgotten so it can be retried. */
function loadPackages() {
	request ??= fetch("/third-party.json")
		.then((response) => {
			if (!response.ok) throw new Error(String(response.status));
			return response.json() as Promise<Packages>;
		})
		.catch((error) => {
			request = undefined;
			throw error;
		});
	return request;
}

export function PackageList({
	kind,
	title,
}: {
	kind: keyof Packages;
	title: string;
}) {
	const t = useTranslations("About");
	const [items, setItems] = useState<Package[]>();
	const [failed, setFailed] = useState(false);
	const [filter, setFilter] = useState("");
	const query = useDeferredValue(filter.trim().toLowerCase());
	async function load() {
		setFailed(false);
		try {
			setItems((await loadPackages())[kind]);
		} catch {
			setFailed(true);
		}
	}
	const shown = items?.filter(
		({ name, license }) =>
			name.toLowerCase().includes(query) ||
			license?.toLowerCase().includes(query),
	);
	return (
		<details
			className="package-list"
			onToggle={(event) => {
				if (event.currentTarget.open && !items) void load();
			}}
		>
			<summary>
				{title}
				<ChevronDown size={18} aria-hidden="true" />
			</summary>
			{shown ? (
				<>
					<input
						type="search"
						className="site-input"
						placeholder={t("filter")}
						aria-label={`${title}: ${t("filter")}`}
						value={filter}
						maxLength={80}
						onChange={(event) => setFilter(event.target.value)}
					/>
					{shown.length > 0 ? (
						<section className="table-scroll" aria-label={title} tabIndex={0}>
							<table>
								<thead>
									<tr>
										<th scope="col">{t("package")}</th>
										<th scope="col">{t("packageVersion")}</th>
										<th scope="col">{t("license")}</th>
									</tr>
								</thead>
								<tbody>
									{shown.map(({ name, version, license, url }) => (
										<tr key={`${name}@${version}`}>
											<td>
												{url ? (
													<a
														href={url}
														target="_blank"
														rel="noopener noreferrer"
													>
														{name}
													</a>
												) : (
													name
												)}
											</td>
											<td>{version}</td>
											<td>{license ?? "—"}</td>
										</tr>
									))}
								</tbody>
							</table>
						</section>
					) : (
						<p role="status">{t("none")}</p>
					)}
				</>
			) : (
				<p role="status">
					{failed ? t("error") : t("loading")}{" "}
					{failed && (
						<button type="button" className="text-link" onClick={load}>
							{t("retry")}
						</button>
					)}
				</p>
			)}
		</details>
	);
}
