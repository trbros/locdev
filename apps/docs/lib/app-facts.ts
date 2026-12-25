import cli from "../generated/cli.json" with { type: "json" };
import frameworks from "../generated/frameworks.json" with { type: "json" };
import starters from "../generated/starters.json" with { type: "json" };

/** Numbers the site states about the app, counted from the data the app itself
 *  ships (generated/*.json, written by the app's repository). */
export const appFacts = {
	frameworks: frameworks.definitions.length,
	commands: cli.categories.reduce(
		(total, category) => total + category.commands.length,
		0,
	),
	starters: starters.length,
};
