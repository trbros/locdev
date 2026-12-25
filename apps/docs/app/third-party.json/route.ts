import packages from "@/lib/generated/app-third-party.json";

export const dynamic = "force-static";

/** Every package shipped in the app, fetched when someone opens the list on
 *  the About page. */
export function GET() {
	return Response.json(packages);
}
