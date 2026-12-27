// Package search and install plans for the mock backend. The real ones talk to
// the official registries: `locdev-deps` (search.rs, add.rs).

import { DaemonError } from "./errors";
import type { DepsReport, PackageCheck, PackageRequest, PackageResponse, Registry } from "./protocol";

const PROVENANCE = "Built and published by its public CI, with a signed record (provenance) in the registry.";

type Entry = Omit<PackageCheck, "exact" | "advisories" | "page"> & { downloads: number };

const catalog: Entry[] = [
  {
    name: "zod",
    version: "4.3.0",
    description: "TypeScript-first schema declaration and validation library with static type inference",
    repository: "https://github.com/colinhacks/zod",
    license: "MIT",
    downloads: 61_200_000,
    signals: [{ level: "good", text: PROVENANCE }],
  },
  {
    name: "zod-to-json-schema",
    version: "3.25.0",
    description: "Converts Zod schemas to Json Schemas",
    repository: "https://github.com/StefanTerdell/zod-to-json-schema",
    license: "ISC",
    downloads: 24_800_000,
    signals: [],
  },
  {
    name: "zodd",
    version: "0.0.1",
    description: "",
    repository: null,
    license: null,
    downloads: 31,
    signals: [
      { level: "blocked", text: "Reported as malware. LocDev doesn't install it." },
      { level: "warning", text: "Few people use it: 31 downloads last week." },
      { level: "warning", text: "It doesn't say where its source code is." },
    ],
  },
  {
    name: "@aws-sdk/client-s3",
    version: "3.990.0",
    description: "AWS SDK for JavaScript S3 Client",
    repository: "https://github.com/aws/aws-sdk-js-v3",
    license: "Apache-2.0",
    downloads: 18_400_000,
    signals: [],
  },
  {
    name: "@aws-sdk/s3-request-presigner",
    version: "3.990.0",
    description: "SigV4 presigner for S3",
    repository: "https://github.com/aws/aws-sdk-js-v3",
    license: "Apache-2.0",
    downloads: 9_100_000,
    signals: [],
  },
];

const page = (name: string) => `https://www.npmjs.com/package/${name}`;

export function handlePackages(req: PackageRequest, report: DepsReport | undefined): PackageResponse {
  const registries: Registry[] = report?.files.includes("composer.json") ? ["npm", "packagist"] : ["npm"];
  const declared = (name: string) => report?.packages.some((p) => p.name === name) ?? false;
  if (req.type === "package_search") {
    const registry = req.registry ?? registries[0];
    const query = req.query.trim().toLowerCase();
    const found = registry === "npm" && query ? catalog.filter((p) => p.name.includes(query)) : [];
    return {
      type: "package_search",
      registry,
      registries,
      hits: found.map((p) => ({
        name: p.name,
        version: p.version,
        description: p.description,
        downloads: { count: p.downloads, period: "week" },
        repository: p.repository,
        page: page(p.name),
        installed: declared(p.name),
      })),
    };
  }
  const packages = req.packages.map(({ name, version, exact }) => {
    const known = catalog.find((p) => p.name === name);
    if (!known) throw new DaemonError("app", `${name}: not found in the registry`, "NOT_FOUND");
    const { downloads: _, ...entry } = known;
    return {
      ...structuredClone(entry),
      version: version ?? entry.version,
      exact: exact ?? !!version,
      page: page(name),
      advisories: [],
    };
  });
  return {
    type: "package_plan",
    project: req.name,
    registry: req.registry,
    packages,
    commands: [
      [
        "npm",
        "install",
        ...(req.dev ? ["--save-dev"] : []),
        ...(req.run_scripts ? [] : ["--ignore-scripts"]),
        ...packages.map((p) => `${p.name}@${p.exact ? "" : "^"}${p.version}`),
      ],
    ],
    files: ["package.json", "package-lock.json"],
    dev: req.dev,
    run_scripts: req.run_scripts,
    warnings: [],
  };
}
