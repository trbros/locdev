"use client";

import { useEffect, useState } from "react";
import { detectPlatform, type ReleasePlatform } from "./releases";

/** The chosen system, starting on the visitor's own once the page is live.
 *  The server renders Windows for everyone, so the HTML can be cached. */
export function usePlatform() {
	const [platform, setPlatform] = useState<ReleasePlatform>("windows");
	const [own, setOwn] = useState<ReleasePlatform | null>(null);
	useEffect(() => {
		const found = detectPlatform(navigator.userAgent).platform;
		if (!found) return;
		setOwn(found);
		setPlatform(found);
	}, []);
	return { platform, setPlatform, own };
}
