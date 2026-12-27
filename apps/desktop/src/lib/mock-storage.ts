// File storage for the mock backend: one site with a few uploads. The real
// server, providers and code are in `locdev-storage`.

import { DaemonError } from "./errors";
import type {
  StorageConnection,
  StorageLogEntry,
  StorageProviderInfo,
  StorageRequest,
  StorageResponse,
  StorageSettings,
  StoredFile,
} from "./protocol";

const now = Date.now();
const provider = (
  provider: StorageProviderInfo["provider"],
  label: string,
  help: string,
  docs: string,
  needs: Partial<Record<"region" | "account" | "endpoint", boolean>>,
): StorageProviderInfo => ({
  provider,
  label,
  help,
  docs,
  needs_region: !!needs.region,
  needs_account: !!needs.account,
  needs_endpoint: !!needs.endpoint,
});

const providers = [
  provider(
    "aws",
    "Amazon S3",
    "In IAM, create a user with an access key and a policy for this bucket only: s3:ListBucket, s3:GetObject, s3:PutObject and s3:DeleteObject.",
    "https://docs.aws.amazon.com/IAM/latest/UserGuide/id_credentials_access-keys.html",
    { region: true },
  ),
  provider(
    "r2",
    "Cloudflare R2",
    "In R2 → Manage API tokens, create a token with Object Read & Write for this bucket. The account ID is on the same page.",
    "https://developers.cloudflare.com/r2/api/tokens/",
    { account: true },
  ),
  provider(
    "custom",
    "S3-compatible",
    "Any service with the S3 API: its address, a region (us-east-1 when it has none) and an access key.",
    "https://docs.aws.amazon.com/AmazonS3/latest/API/Welcome.html",
    { region: true, endpoint: true },
  ),
];

const photo = `<svg xmlns="http://www.w3.org/2000/svg" width="320" height="200"><rect width="320" height="200" fill="#fb923c"/><circle cx="160" cy="100" r="60" fill="#fff7ed"/></svg>`;
const connections: StorageConnection[] = [];
const settings = new Map<string, StorageSettings>([["acme-shop", { bucket: "acme-shop" }]]);
const files = new Map<string, StoredFile[]>([
  [
    "acme-shop",
    [
      { key: "uploads/mug-orange.svg", size: photo.length, modified: now - 90_000, content_type: "image/svg+xml" },
      { key: "uploads/price-list.csv", size: 22, modified: now - 3600_000, content_type: "text/csv" },
      { key: "logo.svg", size: photo.length, modified: now - 86_400_000, content_type: "image/svg+xml" },
    ],
  ],
]);
const requests: StorageLogEntry[] = [
  {
    at: now - 60_000,
    method: "PUT",
    bucket: "acme-shop",
    key: "uploads/big.png",
    status: 403,
    signed_url: true,
    error: "SignatureDoesNotMatch: The request isn't the one that was signed.",
  },
  {
    at: now - 90_000,
    method: "PUT",
    bucket: "acme-shop",
    key: "uploads/mug-orange.svg",
    status: 200,
    signed_url: true,
    error: null,
  },
];
const written = new Set<string>();

function env(s: StorageSettings) {
  const real = connections.find((c) => c.id === s.connection);
  return [
    { key: "AWS_ACCESS_KEY_ID", value: real?.access_key_id ?? "locdev-acme-shop" },
    { key: "AWS_SECRET_ACCESS_KEY", value: real ? null : "4d1f0c" },
    { key: "AWS_REGION", value: real?.region ?? "us-east-1" },
    { key: "AWS_BUCKET", value: s.bucket },
    { key: "AWS_ENDPOINT_URL_S3", value: real ? `https://${real.account}.example.com` : "http://127.0.0.1:4570" },
  ];
}

export function handleStorage(
  req: StorageRequest,
  sites: { name: string; framework: string }[],
): StorageResponse | { type: "ok" } {
  const status = (): StorageResponse => ({
    type: "storage_status",
    port: 4570,
    error: null,
    connections: structuredClone(connections),
    providers,
    sites: sites.map(({ name }) => {
      const s = settings.get(name) ?? null;
      return {
        name,
        settings: structuredClone(s),
        default_bucket: name,
        env: s ? env(s) : [],
        replaces: s && name === "acme-shop" ? ["AWS_BUCKET"] : [],
        error: null,
        restart_needed: !!s?.connection,
      };
    }),
  });
  const own = (name: string) => files.get(name) ?? files.set(name, []).get(name)!;
  switch (req.type) {
    case "storage_status":
      return status();
    case "storage_connect": {
      const at = connections.findIndex((c) => c.id === req.connection.id);
      if (at < 0 && !req.secret) throw new DaemonError("app", "the secret key is missing", "INVALID_INPUT");
      if (at < 0) connections.push(req.connection);
      else connections[at] = req.connection;
      return status();
    }
    case "storage_disconnect": {
      const user = [...settings].find(([, s]) => s.connection === req.id);
      if (user)
        throw new DaemonError(
          "app",
          `${req.id} is used by ${user[0]}; choose another storage for it first`,
          "CONFLICT",
        );
      connections.splice(
        connections.findIndex((c) => c.id === req.id),
        1,
      );
      return status();
    }
    case "storage_test":
    case "storage_upload":
      if (req.type === "storage_upload")
        own(req.name).unshift({ key: req.key, size: 48_211, modified: Date.now(), content_type: "image/svg+xml" });
      return { type: "ok" };
    case "storage_use":
      if (req.settings) settings.set(req.name, req.settings);
      else settings.delete(req.name);
      return status();
    case "storage_files": {
      const inside = own(req.name).filter((f) => f.key.startsWith(req.prefix));
      const rest = (f: StoredFile) => f.key.slice(req.prefix.length);
      const folders = new Set(
        inside.filter((f) => rest(f).includes("/")).map((f) => `${req.prefix}${rest(f).split("/")[0]}/`),
      );
      return {
        type: "storage_files",
        folders: [...folders],
        files: structuredClone(inside.filter((f) => !rest(f).includes("/"))),
        next: null,
      };
    }
    case "storage_read": {
      const csv = req.key.endsWith(".csv");
      return {
        type: "storage_content",
        content_type: csv ? "text/csv" : "image/svg+xml",
        base64: btoa(csv ? "sku,price\nmug,12.50\n" : photo),
        truncated: false,
      };
    }
    case "storage_delete":
      files.set(
        req.name,
        own(req.name).filter((f) => !req.keys.includes(f.key)),
      );
      return { type: "ok" };
    case "storage_link":
      return {
        type: "storage_link",
        url: `http://127.0.0.1:4570/${req.name}/${req.key}?X-Amz-Expires=${req.expires}&X-Amz-Signature=9f2c`,
      };
    case "storage_requests":
      return { type: "storage_requests", requests: req.name === "acme-shop" ? structuredClone(requests) : [] };
    case "storage_setup":
    case "storage_setup_apply": {
      const framework = sites.find((s) => s.name === req.name)?.framework ?? "";
      if (req.type === "storage_setup_apply") written.add(req.name);
      const done = written.has(req.name);
      const file = (path: string, content: string, library: boolean) => ({ path, content, diff: null, library });
      return {
        type: "storage_setup",
        framework,
        note: "LocDev adds the upload route, the code that signs the links and a function for the page that sends the file.",
        docs: "https://nextjs.org/docs/app/api-reference/file-conventions/route",
        files: done
          ? []
          : [
              file("storage/storage.mjs", "// @locdev/storage\n", true),
              file("storage/browser.mjs", "// @locdev/storage\n", true),
              file(
                "app/api/uploads/route.ts",
                `import { handleUpload, isLocal } from "../../../storage/storage.mjs";\n\nexport function POST(request: Request) {\n  return handleUpload(request, { allowed: isLocal() });\n}\n`,
                false,
              ),
            ],
        steps: [
          {
            text: "In the page, send a file and show it. Save the key with your data.",
            file: null,
            code: `import { uploadFile } from "../storage/browser.mjs";\n\nconst { key, view } = await uploadFile(input.files[0]);\nimage.src = view;`,
          },
        ],
        packages: ["@aws-sdk/client-s3", "@aws-sdk/s3-request-presigner"],
        registry: "npm",
        hash: "1",
      };
    }
  }
}
