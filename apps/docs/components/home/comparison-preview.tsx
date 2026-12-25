import { ArrowRight, Check, Minus, X } from "lucide-react";
import Image from "next/image";
import { getTranslations } from "next-intl/server";
import { Link } from "@/i18n/navigation";
import { groups, type ToolId, tools } from "@/lib/comparison-matrix";
import { brandImages } from "@/lib/comparison-view";

const shownTools: ToolId[] = [
	"locdev",
	"herd",
	"laragon",
	"ddev",
	"valet",
	"compose",
];
const shownFeatures = [
	"native",
	"windows",
	"linux",
	"opensource",
	"next",
	"python",
	"https",
	"mail",
	"diagnostics",
];
const icons = { yes: Check, partial: Minus, no: X } as const;

/** A summary read straight from the comparison matrix, gaps included. */
export async function ComparisonPreview() {
	const [t, m] = await Promise.all([
		getTranslations("Home.compare"),
		getTranslations("ComparisonMatrix"),
	]);
	const features = shownFeatures.flatMap((id) =>
		groups.flatMap((group) => group.features.filter((item) => item.id === id)),
	);
	return (
		<section className="page-container section-pad compare-preview">
			<div className="compare-preview-heading">
				<h2 className="section-heading">{t("title")}</h2>
				<div>
					<p className="lead">{t("body")}</p>
					<Link href="/compare" className="text-link">
						{t("full")}
						<ArrowRight size={15} aria-hidden="true" />
					</Link>
				</div>
			</div>
			<section className="table-scroll" tabIndex={0} aria-label={t("caption")}>
				<table className="compare-mini">
					<caption className="sr-only">{t("caption")}</caption>
					<thead>
						<tr>
							<th scope="col">{t("feature")}</th>
							{shownTools.map((id) => {
								const tool = tools.find((item) => item.id === id);
								return (
									<th key={id} scope="col" data-own={id === "locdev"}>
										<Image
											src={brandImages[id]}
											alt=""
											width={22}
											height={22}
										/>
										{tool?.name}
									</th>
								);
							})}
						</tr>
					</thead>
					<tbody>
						{features.map((feature) => (
							<tr key={feature.id}>
								<th scope="row">{m(`features.${feature.id}.label`)}</th>
								{shownTools.map((id) => {
									const { status } = feature.cells[id];
									const Icon = icons[status as keyof typeof icons];
									return (
										<td
											key={id}
											data-status={status}
											data-own={id === "locdev"}
										>
											{Icon ? <Icon size={17} aria-hidden="true" /> : "?"}
											<span className="sr-only">{m(`status.${status}`)}</span>
										</td>
									);
								})}
							</tr>
						))}
					</tbody>
				</table>
			</section>
			<p className="compare-key">
				{(["yes", "partial", "no", "unknown"] as const).map((status) => {
					const Icon = icons[status as keyof typeof icons];
					return (
						<span key={status} data-status={status}>
							{Icon ? <Icon size={15} aria-hidden="true" /> : <b>?</b>}
							{m(`status.${status}`)}
						</span>
					);
				})}
			</p>
		</section>
	);
}
