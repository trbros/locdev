/** Structured data. `<` is escaped, so no text can close the script. */
export function JsonLd({ graph }: { graph: object[] }) {
	return (
		<script
			type="application/ld+json"
			// biome-ignore lint/security/noDangerouslySetInnerHtml: JSON with `<` escaped is the documented way to write JSON-LD
			dangerouslySetInnerHTML={{
				__html: JSON.stringify({
					"@context": "https://schema.org",
					"@graph": graph,
				}).replace(/</g, "\\u003c"),
			}}
		/>
	);
}
