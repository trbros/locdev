// The npm packages that ship to people may only have these licenses; the
// crates' list is in deny.toml. Run it in a folder with a pnpm-lock.yaml,
// after `pnpm install`.
import { execSync } from "node:child_process";

const allowed = new Set([
  "0BSD",
  "Apache-2.0",
  "BSD-2-Clause",
  "BSD-3-Clause",
  "BlueOak-1.0.0",
  "CC-BY-4.0",
  "CC0-1.0",
  "ISC",
  "MIT",
  "MIT-0",
  "MPL-2.0",
  "OFL-1.1",
  "Python-2.0",
  "Unicode-3.0",
  "Unlicense",
  "Zlib",
]);
/** Looked at one by one, and why they are fine. */
const exceptions = {
  "@img/sharp-libvips": "LGPL library loaded by sharp, unchanged; it runs on the site's server and isn't given to anyone",
};

/** One license of an "A OR B" is enough; "A AND B" needs both. */
const ok = (license) =>
  license
    .replace(/[()]/g, "")
    .split(" OR ")
    .some((option) => option.split(" AND ").every((id) => allowed.has(id.trim())));

const list = JSON.parse(execSync("pnpm licenses list --prod --json", { encoding: "utf8", maxBuffer: 64 << 20 }));
const packages = Object.entries(list).flatMap(([license, of]) => of.map((p) => ({ name: p.name, license })));
const refused = packages.filter((p) => !ok(p.license) && !Object.keys(exceptions).some((e) => p.name.startsWith(e)));
for (const { name, license } of refused) console.error(`${name}: ${license}`);
if (refused.length) {
  console.error("\nLicense not in the list of .github/scripts/licenses.mjs");
  process.exit(1);
}
console.log(`${packages.length} npm packages with an allowed license`);
