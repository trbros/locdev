/** Plain-text FAQ paragraphs from next-intl's raw messages. No HTML parsing:
 *  only `backticks` become inline code. */
export function faqParagraphs(value: unknown): string[] {
	if (typeof value === "string") return [value];
	if (!value || typeof value !== "object" || Array.isArray(value)) return [];
	return Object.entries(value as Record<string, unknown>)
		.filter(([key, text]) => /^p\d+$/.test(key) && typeof text === "string")
		.sort(([a], [b]) => Number(a.slice(1)) - Number(b.slice(1)))
		.map(([, text]) => text as string);
}

export function FAQAnswer({ value }: { value: unknown }) {
	return (
		<div className="faq-answer">
			{faqParagraphs(value).map((paragraph) => (
				<p key={paragraph.slice(0, 24)}>
					{paragraph
						.split(/`([^`]+)`/)
						.map((part, index) =>
							index % 2 ? <code key={part}>{part}</code> : part,
						)}
				</p>
			))}
		</div>
	);
}
