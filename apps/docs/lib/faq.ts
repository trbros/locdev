import { getTranslations } from "next-intl/server";
import type { FaqEntry } from "@/components/faq/faq-list";
import { route } from "./routes.generated";

const links = [
	"/license",
	route("docs.$slug", { slug: "architecture" }),
	route("docs.$slug", { slug: "installation" }),
	"/download",
	route("docs.$slug", { slug: "security" }),
] as const;

/** The questions people ask before installing (home and FAQ page). */
export async function getMainFaq(): Promise<FaqEntry[]> {
	const t = await getTranslations("FAQ");
	return ([1, 2, 3, 4, 5] as const).map((n) => ({
		id: ["free", "docker", "systems", "warning", "changes"][n - 1],
		question: t(`q${n}`),
		answer: t.raw(`a${n}`),
		link: { href: links[n - 1], label: t(`link${n}`) },
	}));
}
