import { ArrowRight, ArrowUpRight } from "lucide-react";
import { getTranslations, setRequestLocale } from "next-intl/server";
import { PageHead, PageNext } from "@/components/layout/page-parts";
import { CommandBlock } from "@/components/ui/command-block";
import { Link } from "@/i18n/navigation";
import { repository } from "@/lib/repository";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import { frameworkRequestUrl } from "@/lib/stacks";
import "../../../styles/project.css";

export const generateMetadata = pageMetadata("contribute");

const issue = (title: string, body: string) =>
	`${repository.issues}?${new URLSearchParams({ title, body })}`;
const ways = [
	{
		key: "bugs",
		href: issue(
			"Bug report",
			"## LocDev version\n\n## OS and architecture\n\n## Steps to reproduce\n\n## Expected and actual behavior\n\n## Relevant logs (remove personal information and secrets)\n",
		),
	},
	{ key: "code", href: repository.pulls },
	{ key: "frameworks", href: frameworkRequestUrl() },
	{
		key: "docs",
		href: issue(
			"Documentation improvement",
			"## Documentation page\n\n## What needs to change\n\n## Suggested correction\n",
		),
	},
	{
		key: "translations",
		href: issue(
			"Translation improvement",
			"## Language\n\n## Page URL\n\n## Current text\n\n## Suggested translation\n",
		),
	},
] as const;

export default async function ContributePage({ params }: LocaleParams) {
	setRequestLocale((await params).locale);
	const t = await getTranslations("Contribute");
	return (
		<>
			<PageHead
				title={t("title")}
				body={t("body")}
				actions={
					<>
						<a
							href={repository.url}
							className="btn-ember"
							target="_blank"
							rel="noopener noreferrer"
						>
							{t("openGithub")}
							<ArrowUpRight size={16} aria-hidden="true" />
						</a>
						<a href="#first-pull-request" className="btn-outline">
							{t("startTitle")}
						</a>
					</>
				}
			/>
			<section className="page-container" aria-labelledby="contribute-ways">
				<h2 className="sr-only" id="contribute-ways">
					{t("waysTitle")}
				</h2>
				<ul className="line-links">
					{ways.map(({ key, href }) => (
						<li key={key}>
							<a href={href} target="_blank" rel="noopener noreferrer">
								<strong>{t(`${key}Title`)}</strong>
								<span>{t(`${key}Body`)}</span>
								<ArrowUpRight size={19} aria-hidden="true" />
							</a>
						</li>
					))}
				</ul>
				<p className="fine-print">{t("reviewNote")}</p>
			</section>
			<section
				className="report"
				id="first-pull-request"
				aria-labelledby="contribute-start"
			>
				<div className="page-container">
					<div>
						<h2 className="section-heading" id="contribute-start">
							{t("startTitle")}
						</h2>
						<ol className="step-list">
							{(["step1", "step2", "step3", "step4"] as const).map((key) => (
								<li key={key}>{t(key)}</li>
							))}
						</ol>
					</div>
					<div>
						<h3 className="sub-heading">{t("clone")}</h3>
						<CommandBlock
							command={`git clone ${repository.clone} locdev\ncd locdev`}
						/>
						<h3 className="sub-heading">{t("checks")}</h3>
						<CommandBlock
							command={
								"cargo fmt --all --check\ncargo clippy --all-targets -- -D warnings\ncargo test"
							}
						/>
						<p className="fine-print">{t("ciNote")}</p>
					</div>
				</div>
			</section>
			<PageNext title={t("fundingTitle")} body={t("fundingBody")}>
				<Link href="/donate" className="btn-outline">
					{t("viewFunding")}
					<ArrowRight size={16} aria-hidden="true" />
				</Link>
			</PageNext>
		</>
	);
}
