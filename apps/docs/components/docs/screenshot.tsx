import { getLocale } from "next-intl/server";
import { AppShot } from "@/components/showcase/app-shot";
import { shotUrl } from "@/lib/screenshots";

/** A real capture of the app inside an article, in the page's language and
 *  theme. It opens full size. */
export async function Screenshot({ name, alt }: { name: string; alt: string }) {
	if (!shotUrl(await getLocale(), "dark", name)) return null;
	return (
		<figure className="doc-shot">
			<AppShot name={name} alt={alt} sizes="(max-width: 960px) 92vw, 760px" />
			<figcaption>{alt}</figcaption>
		</figure>
	);
}
