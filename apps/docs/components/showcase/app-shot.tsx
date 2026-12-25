import { getLocale } from "next-intl/server";
import { shotUrl } from "@/lib/screenshots";
import { ZoomableShot } from "./zoomable-shot";

/** An app capture in the page's language and theme that opens full size. */
export async function AppShot({
	name,
	alt,
	sizes,
	className,
}: {
	name: string;
	alt: string;
	sizes?: string;
	className?: string;
}) {
	const locale = await getLocale();
	const dark = shotUrl(locale, "dark", name);
	const light = shotUrl(locale, "light", name);
	if (!dark || !light) return null;
	return (
		<ZoomableShot
			shot={{ dark, light, alt }}
			sizes={sizes}
			className={className}
		/>
	);
}
