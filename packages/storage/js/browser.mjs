// @locdev/storage 0.1.0, https://locdev.app/docs/storage
//
// Runs in the browser: asks your server for a signed link and sends the file
// straight to the storage with it. There are no keys here.
//
//   const { key, view } = await uploadFile(input.files[0]);
//   image.src = view;

/**
 * @param file from an `<input type="file">` or a drop
 * @param options `endpoint` is the route that signs; `onProgress` gets 0 to 1
 * @returns `key`, to save with your data, and `view`, a link that shows the file
 */
export async function uploadFile(file, { endpoint = "/api/uploads", headers = {}, onProgress } = {}) {
  const answer = await fetch(endpoint, {
    method: "POST",
    headers: { "Content-Type": "application/json", ...headers },
    body: JSON.stringify({ name: file.name, type: file.type, size: file.size }),
  });
  const upload = await answer.json().catch(() => ({}));
  if (!answer.ok) throw new Error(upload.error ?? `The server answered ${answer.status}.`);

  // XMLHttpRequest, because fetch doesn't report upload progress.
  await new Promise((resolve, reject) => {
    const request = new XMLHttpRequest();
    request.open(upload.method, upload.url);
    for (const [name, value] of Object.entries(upload.headers)) request.setRequestHeader(name, value);
    request.upload.onprogress = (e) => e.lengthComputable && onProgress?.(e.loaded / e.total);
    request.onload = () =>
      request.status < 300 ? resolve() : reject(new Error(`The storage refused the file (${request.status}).`));
    // The browser hides why; on a real service it is almost always CORS.
    request.onerror = () => reject(new Error("Couldn't reach the storage. In production, check the bucket's CORS rules."));
    request.send(file);
  });
  return { key: upload.key, view: upload.view };
}
