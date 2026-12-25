import { getTranslations } from "next-intl/server";
import { DomainPlayground } from "@/components/playground/domain-playground";
import { StackIcon } from "@/components/stacks/stack-icon";
import { type Stack, stacks } from "@/lib/stacks";

const ids: Stack["id"][] = [
	"laravel",
	"nextjs",
	"django",
	"rails",
	"wordpress",
	"astro",
	"html",
];

export async function PlaygroundSection() {
	const [t, l] = await Promise.all([
		getTranslations("Home.playground"),
		getTranslations("Labels"),
	]);
	const choices = ids.flatMap((id) => stacks.filter((item) => item.id === id));
	return (
		<section className="page-container section-pad playground-section">
			<div className="playground-heading">
				<h2 className="section-heading">{t("title")}</h2>
				<p className="lead">{t("body")}</p>
			</div>
			<DomainPlayground
				initialName={l("exampleSite")}
				stacks={choices.map(({ id, name, commands }) => ({
					id,
					name,
					command: commands.run ?? "",
				}))}
				icons={Object.fromEntries(
					choices.map((stack) => [
						stack.id,
						<StackIcon key={stack.id} stack={stack} className="size-6" />,
					]),
				)}
			/>
		</section>
	);
}
