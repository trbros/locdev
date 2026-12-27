// @locdev/storage 0.1.0, https://locdev.app/docs/storage
//
// Files in S3-compatible storage: LocDev's own server while you develop, and
// Amazon S3, Cloudflare R2 or another service in production. The code is the
// same; only the environment changes:
//
//   AWS_ACCESS_KEY_ID, AWS_SECRET_ACCESS_KEY, AWS_REGION   the account
//   AWS_BUCKET                                             where files go
//   AWS_ENDPOINT_URL_S3                                    not needed on Amazon S3
//   AWS_USE_PATH_STYLE_ENDPOINT                            "true" for R2 and others
//
// LocDev sets them for the site it runs. In production, set them at your host.
// Server only: never import this file from code that runs in the browser.

import { randomUUID } from "node:crypto";

import {
  DeleteObjectCommand,
  GetObjectCommand,
  ListObjectsV2Command,
  PutObjectCommand,
  S3Client,
} from "@aws-sdk/client-s3";
import { getSignedUrl } from "@aws-sdk/s3-request-presigner";

let client;

/** The SDK's client, made on first use so that a build doesn't need the keys. */
export function s3() {
  // The SDK reads the keys, the region and the endpoint from the environment.
  client ??= new S3Client({
    forcePathStyle: process.env.AWS_USE_PATH_STYLE_ENDPOINT === "true",
    // A signed link is made before the file exists, so it can't have a checksum.
    requestChecksumCalculation: "WHEN_REQUIRED",
    responseChecksumValidation: "WHEN_REQUIRED",
  });
  return client;
}

/** Whether files go to LocDev's own server, on this computer. */
export function isLocal() {
  return (process.env.AWS_ENDPOINT_URL_S3 ?? "").startsWith("http://127.0.0.1:");
}

function bucket() {
  const name = process.env.AWS_BUCKET;
  if (!name) throw new Error("AWS_BUCKET isn't set: choose where this site's files go in LocDev, or set it at your host");
  return name;
}

/**
 * A key nobody can guess or collide with, that still ends in the file's name.
 * What the visitor typed never chooses the folder.
 */
export function newKey(name, folder = "uploads") {
  const safe = String(name)
    .normalize("NFKD")
    .replace(/[^\w.-]+/g, "-")
    .replace(/^[-.]+/, "")
    .slice(-80);
  return `${folder}/${randomUUID()}-${safe || "file"}`;
}

/** Thrown when an upload isn't allowed; its message is safe to show. */
export class UploadError extends Error {}

/**
 * Lets the browser send one file straight to the storage, without it going
 * through your server. The link works only for this type and this size.
 *
 * @param file what the browser says it will send: `{ name, type, size }`
 * @param options `types` accepts "image/*"; `maxBytes` is 10 MB by default
 */
export async function createUpload(file, options = {}) {
  const { types = ["image/*", "application/pdf"], maxBytes = 10 * 1024 * 1024, folder, expiresIn = 300 } = options;
  const { name, type, size } = file ?? {};
  if (typeof name !== "string" || typeof type !== "string" || !Number.isSafeInteger(size) || size < 1)
    throw new UploadError("Send the file's name, type and size.");
  const allowed = types.some((t) => (t.endsWith("/*") ? type.startsWith(t.slice(0, -1)) : t === type));
  if (!allowed) throw new UploadError(`Files of type "${type || "unknown"}" aren't accepted.`);
  if (size > maxBytes) throw new UploadError(`The file is larger than ${Math.floor(maxBytes / 1024 / 1024)} MB.`);

  const key = newKey(name, folder);
  const command = new PutObjectCommand({ Bucket: bucket(), Key: key, ContentType: type, ContentLength: size });
  const url = await getSignedUrl(s3(), command, {
    expiresIn,
    // Signed too, so the browser can't send another type or a bigger file.
    signableHeaders: new Set(["host", "content-type", "content-length"]),
  });
  return { key, url, method: "PUT", headers: { "Content-Type": type } };
}

/** A link to a private file that stops working after `expiresIn` seconds. */
export function fileUrl(key, { expiresIn = 3600, download } = {}) {
  const disposition = download && `attachment; filename="${String(download).replace(/[^\w. -]/g, "_")}"`;
  return getSignedUrl(
    s3(),
    new GetObjectCommand({ Bucket: bucket(), Key: key, ResponseContentDisposition: disposition || undefined }),
    { expiresIn },
  );
}

/** Saves a file your server already has (a Buffer, a Uint8Array or a string). */
export async function saveFile(key, body, type = "application/octet-stream") {
  await s3().send(new PutObjectCommand({ Bucket: bucket(), Key: key, Body: body, ContentType: type }));
  return key;
}

export async function deleteFile(key) {
  await s3().send(new DeleteObjectCommand({ Bucket: bucket(), Key: key }));
}

/** Up to 1000 files; pass `next` back for more. */
export async function listFiles(prefix = "", next) {
  const page = await s3().send(
    new ListObjectsV2Command({ Bucket: bucket(), Prefix: prefix, ContinuationToken: next }),
  );
  return {
    files: (page.Contents ?? []).map((f) => ({ key: f.Key, size: f.Size, modified: f.LastModified })),
    next: page.NextContinuationToken,
  };
}

/**
 * What an upload route answers: an HTTP status and the JSON to send.
 *
 * @param file the JSON the browser sent: `{ name, type, size }`
 * @param allowed your answer to "may this visitor upload?"
 */
export async function answerUpload(file, { allowed, ...options }) {
  if (!allowed) return { status: 403, body: { error: "You can't upload files." } };
  try {
    const upload = await createUpload(file, options);
    // `view` shows the file right after the upload.
    return { status: 200, body: { ...upload, view: await fileUrl(upload.key) } };
  } catch (error) {
    if (error instanceof UploadError) return { status: 400, body: { error: error.message } };
    throw error;
  }
}

/** The same, for frameworks whose routes take a `Request` and return a `Response`. */
export async function handleUpload(request, options) {
  const { status, body } = await answerUpload(await request.json().catch(() => null), options);
  return Response.json(body, { status });
}
