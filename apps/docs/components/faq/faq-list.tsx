import { ArrowRight } from "lucide-react";
import { Link } from "@/i18n/navigation";
import { FAQAnswer } from "./faq-answer";
import { QuestionList } from "./question-list";

export type FaqEntry = {
	id: string;
	question: string;
	answer: unknown;
	link?: { href: string; label: string };
};

/** Questions with their answers in the HTML, closed until opened. */
export function FaqList({ entries }: { entries: FaqEntry[] }) {
	return (
		<QuestionList
			items={entries.map(({ id, question, answer, link }) => ({
				id,
				question,
				answer: (
					<>
						<FAQAnswer value={answer} />
						{link && (
							<Link href={link.href} className="text-link mt-4">
								{link.label}
								<ArrowRight size={15} aria-hidden="true" />
							</Link>
						)}
					</>
				),
			}))}
		/>
	);
}
