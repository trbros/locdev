import { ArrowRight } from "lucide-react";
import { getTranslations } from "next-intl/server";
import { StackIcon } from "@/components/stacks/stack-icon";
import { Link } from "@/i18n/navigation";
import { appFacts } from "@/lib/app-facts";
import { type Stack, stacks } from "@/lib/stacks";

const shown: Stack["id"][] = [
	"laravel",
	"nextjs",
	"vue",
	"rails",
	"wordpress",
	"django",
	"nuxt",
	"rust",
	"react",
	"nestjs",
	"php",
	"astro",
	"go",
	"sveltekit",
	"spring",
	"fastapi",
	"angular",
	"dotnet",
	"flask",
	"vite",
];

export async function StackWall() {
	const t = await getTranslations("Home.stacks");
	return (
		<section className="page-container stack-wall">
			<div>
				<h2 className="sub-heading">{t("title")}</h2>
				<p>{t("body", { count: appFacts.frameworks })}</p>
				<Link href="/stacks" className="text-link">
					{t("all")}
					<ArrowRight size={15} aria-hidden="true" />
				</Link>
			</div>
			<ul>
				{shown.map((id) => {
					const stack = stacks.find((item) => item.id === id);
					return stack ? (
						<li key={id}>
							<Link href={{ pathname: "/stacks", query: { stack: id } }}>
								<StackIcon stack={stack} className="size-[22px]" />
								{/* Alone, "Go" reads as a generic link to search engines. */}
								{id === "go" ? "Golang" : stack.name}
							</Link>
						</li>
					) : null;
				})}
			</ul>
		</section>
	);
}
