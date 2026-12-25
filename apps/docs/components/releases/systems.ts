import type { ComponentType, SVGProps } from "react";
import { Apple, Linux, Windows } from "@/components/system-icons";
import {
	assetFormat,
	type ReleaseAsset,
	type ReleasePlatform,
} from "@/lib/releases";

/** The systems' own marks (svgl.app). */
export const systems: {
	id: ReleasePlatform;
	name: string;
	Icon: ComponentType<SVGProps<SVGSVGElement>>;
}[] = [
	{ id: "windows", name: "Windows", Icon: Windows },
	{ id: "macos", name: "macOS", Icon: Apple },
	{ id: "linux", name: "Linux", Icon: Linux },
];

const architectures: Record<string, string> = {
	"macos-arm64": "Apple Silicon",
	"macos-x64": "Intel",
	arm64: "ARM64",
	x64: "x64",
	universal: "Universal",
};
export const architectureName = (asset: ReleaseAsset) =>
	architectures[`${asset.platform}-${asset.architecture}`] ??
	architectures[asset.architecture ?? ""] ??
	"";

/** The format, and then the processor, that most people want come first. */
const formats = [/dmg/i, /\.exe/i, /msi/i, /\.deb/, /\.rpm/];
const rank = (asset: ReleaseAsset) => {
	const format = formats.findIndex((item) =>
		item.test(assetFormat(asset.name)),
	);
	const common = asset.platform === "macos" ? "arm64" : "x64";
	return (
		(format < 0 ? formats.length : format) * 2 +
		Number(asset.architecture !== common)
	);
};
export const byPreference = (a: ReleaseAsset, b: ReleaseAsset) =>
	rank(a) - rank(b);
