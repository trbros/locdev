"use client";

import { Accordion } from "@base-ui/react/accordion";
import { Plus } from "lucide-react";
import type { ReactNode } from "react";

export function QuestionList({
	items,
}: {
	items: { id: string; question: string; answer: ReactNode }[];
}) {
	return (
		<Accordion.Root className="qa-list" hiddenUntilFound>
			{items.map(({ id, question, answer }) => (
				<Accordion.Item key={id} value={id} className="qa-item" id={id}>
					<Accordion.Header>
						<Accordion.Trigger className="qa-trigger">
							{question}
							<Plus size={18} aria-hidden="true" />
						</Accordion.Trigger>
					</Accordion.Header>
					<Accordion.Panel className="qa-panel">
						<div>{answer}</div>
					</Accordion.Panel>
				</Accordion.Item>
			))}
		</Accordion.Root>
	);
}
