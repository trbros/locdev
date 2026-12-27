// What the browser gets to upload with, signed by the official SDK. No network:
// signing is only a calculation. CI installs the SDK first.
import assert from "node:assert/strict";
import { test } from "node:test";

Object.assign(process.env, {
  AWS_ACCESS_KEY_ID: "key",
  AWS_SECRET_ACCESS_KEY: "secret",
  AWS_REGION: "us-east-1",
  AWS_BUCKET: "shop",
  AWS_ENDPOINT_URL_S3: "http://127.0.0.1:4570",
});

const { answerUpload, fileUrl, isLocal, newKey } = await import("./storage.mjs");
const photo = { name: "Café da manhã.png", type: "image/png", size: 5 };

test("a link only takes the type and the size that were signed", async () => {
  const { status, body } = await answerUpload(photo, { allowed: true });
  assert.equal(status, 200);
  const url = new URL(body.url);
  assert.equal(url.origin + url.pathname, `http://127.0.0.1:4570/shop/${body.key}`);
  assert.equal(url.searchParams.get("X-Amz-SignedHeaders"), "content-length;content-type;host");
  assert.equal(url.searchParams.get("X-Amz-Expires"), "300");
  assert.ok(!body.url.includes("checksum"));
  assert.deepEqual(body.headers, { "Content-Type": "image/png" });
  assert.ok(!JSON.stringify(body).includes("secret"));
});

test("what isn't allowed gets no link", async () => {
  const refused = async (file, options) => (await answerUpload(file, { allowed: true, ...options })).status;
  assert.equal(await refused(photo, { allowed: false }), 403);
  assert.equal(await refused({ ...photo, type: "text/html" }), 400);
  assert.equal(await refused({ ...photo, type: "image" }), 400);
  assert.equal(await refused({ ...photo, size: 11 * 1024 * 1024 }), 400);
  assert.equal(await refused({ ...photo, size: "5" }), 400);
  assert.equal(await refused(null), 400);
});

test("a key never leaves its folder", () => {
  assert.match(newKey("../../etc/passwd"), /^uploads\/[0-9a-f-]{36}-[\w-][\w.-]*$/);
  assert.match(newKey(""), /-file$/);
});

test("files are shown with a link of their own", async () => {
  const url = new URL(await fileUrl("uploads/a b.png", { expiresIn: 60, download: 'x".png' }));
  assert.equal(url.pathname, "/shop/uploads/a%20b.png");
  assert.equal(url.searchParams.get("response-content-disposition"), 'attachment; filename="x_.png"');
  assert.ok(isLocal());
});
