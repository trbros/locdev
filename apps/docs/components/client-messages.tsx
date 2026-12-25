import { type Messages, NextIntlClientProvider } from "next-intl";
import { getMessages } from "next-intl/server";
import type { ReactNode } from "react";

/** Namespaces read by client components present on every page. */
const shared = [
	"Cookies",
	"DocCode",
	"DocsSearch",
	"Labels",
	"MegaMenu",
	"Nav",
	"NotFound",
	"PageError",
	"Shots",
] as const;

/** A namespace, or one part of it: `Home.install`. */
type Namespace = keyof Messages | `${keyof Messages & string}.${string}`;

/** Only the messages the client components of a page read. */
export async function clientMessages(
	...namespaces: Namespace[]
): Promise<Partial<Messages>> {
	const messages = await getMessages();
	const picked: Record<string, unknown> = {};
	for (const namespace of [...shared, ...namespaces]) {
		const [name, part] = namespace.split(".") as [keyof Messages, string?];
		const group = messages[name] as Record<string, unknown>;
		picked[name] = part
			? { ...(picked[name] as object), [part]: group[part] }
			: group;
	}
	return picked as Partial<Messages>;
}

/** Wraps client components that read more than the shared namespaces. */
export async function ClientMessages({
	namespaces,
	children,
}: {
	namespaces: Namespace[];
	children: ReactNode;
}) {
	return (
		<NextIntlClientProvider messages={await clientMessages(...namespaces)}>
			{children}
		</NextIntlClientProvider>
	);
}
