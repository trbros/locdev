"use client";

import { Search } from "lucide-react";
import { openSearch } from "./docs-search";

/** Opens the header's search. */
export function DocsSearchButton({ label }: { label: string }) {
	return (
		<button type="button" className="docs-search-button" onClick={openSearch}>
			<Search size={19} aria-hidden="true" />
			{label}
		</button>
	);
}
