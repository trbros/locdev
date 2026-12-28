# File storage

Many sites send files straight from the browser to Amazon S3, Cloudflare R2 or a similar service, and show them with **signed links**: addresses that open one file and stop working after a while. LocDev has a storage server of its own that does the same on your computer, so you can build and test uploads without an account, a bill or the internet.

- It speaks the S3 API and **checks the signatures for real** ([AWS Signature Version 4](https://docs.aws.amazon.com/AmazonS3/latest/API/sig-v4-authenticating-requests.html)). A link that expired, was changed or belongs to another site is refused, as it would be in production.
- Your site uses the **official SDK**. Going to the real service changes the environment, not the code.
- Each site has its own keys and its own bucket.

## Turn it on for a site

In the app, open **Tools → Storage**, pick the site and choose **LocDev, on this computer**. In the terminal:

```bash
locdev storage use local shop
```

Restart the site so its processes get the variables:

| Variable                                                               | What it is                                                       |
| ---------------------------------------------------------------------- | ---------------------------------------------------------------- |
| `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`                           | the site's keys                                                  |
| `AWS_REGION`, `AWS_DEFAULT_REGION`                                     | the region                                                       |
| `AWS_BUCKET`                                                           | where the files go                                               |
| `AWS_ENDPOINT_URL_S3`, `AWS_ENDPOINT`                                  | the server's address (not set for Amazon S3)                     |
| `AWS_USE_PATH_STYLE_ENDPOINT`                                          | `true` when the bucket goes in the path                          |
| `AWS_REQUEST_CHECKSUM_CALCULATION`, `AWS_RESPONSE_CHECKSUM_VALIDATION` | `when_required`: other services may not know newer AWS checksums |
| `FILESYSTEM_DISK`                                                      | `s3`, only in Laravel                                            |

The official SDKs [read the endpoint by themselves](https://docs.aws.amazon.com/sdkref/latest/guide/feature-ss-endpoints.html). Nothing is written to the project's `.env`; while the storage is on, these win over the same names there, and the page lists which ones.

## Add the upload code

**Upload code…** (or `locdev storage setup shop`) shows the code for your framework and the official packages it needs. Nothing is written or installed until you confirm, and `--dry-run` only shows it. The code is commented, belongs to your project and doesn't need LocDev to run.

| Project                                                    | What LocDev does                                                                    |
| ---------------------------------------------------------- | ----------------------------------------------------------------------------------- |
| Next.js (App Router), Nuxt, SvelteKit, Astro               | creates the upload route, the signing code and a function for the page              |
| Next.js (Pages Router)                                     | creates the signing code and shows the route to add                                 |
| Express, Fastify, NestJS, Hono, Koa, Elysia, plain Node.js | creates the signing code and shows the route to add                                 |
| Django, Flask, FastAPI                                     | creates `object_storage.py` and shows the route to add                              |
| Laravel                                                    | sets the `s3` disk by the environment and shows a route with `temporaryUploadUrl`   |
| PHP                                                        | creates `object_storage.php` and shows the route to add                             |
| Ruby on Rails                                              | shows the Active Storage configuration                                              |
| Go                                                         | creates the `storage` package and shows the route to add                            |
| .NET and other stacks                                      | the variables only; there is no LocDev code yet                                     |
| React, Vue and other apps with no server                   | the variables only: links are signed on a server, because keys in a page are public |
| WordPress                                                  | the variables only: sending uploads to a bucket is a plugin's job                   |

In the page, with the JavaScript code:

```js
import { uploadFile } from "../storage/browser.mjs";

const { key, view } = await uploadFile(input.files[0]);
image.src = view; // save `key` with your data and make a new link when you need it
```

> [!IMPORTANT]
> The route LocDev writes accepts uploads **only with the local storage** (`allowed: isLocal()`). Before you deploy, put your own login check there. Until you do, nobody can upload in production.

## See the files

**Tools → Storage → Files** shows what each site uploaded, by folder, with a preview of images and text. You can send and delete files, and copy, open or download a file by a signed link that lasts from 1 minute to 7 days. **Recent requests** shows what the server answered and, when it refused, why: expired link, other type, other size, wrong key.

![The site's files with a preview, and the requests the server received](screenshot:storage)

```bash
locdev storage files shop --prefix uploads/
locdev storage link uploads/photo.png --site shop --minutes 10
locdev storage put photo.png shop --as uploads/photo.png
locdev storage requests shop
```

## Use the real service

To try a site against the real service, add an account in **Tools → Storage → Accounts** and choose it for the site. The bucket has to exist already.

| Service                                                                                       | Besides the access key it needs      |
| --------------------------------------------------------------------------------------------- | ------------------------------------ |
| [Amazon S3](https://docs.aws.amazon.com/IAM/latest/UserGuide/id_credentials_access-keys.html) | the region                           |
| [Cloudflare R2](https://developers.cloudflare.com/r2/api/tokens/)                             | the account ID                       |
| [DigitalOcean Spaces](https://docs.digitalocean.com/products/spaces/how-to/manage-access/)    | the region                           |
| [Backblaze B2](https://www.backblaze.com/docs/cloud-storage-call-the-s3-compatible-api)       | the region                           |
| [Wasabi](https://docs.wasabi.com/docs/creating-a-new-access-key)                              | the region                           |
| [Supabase Storage](https://supabase.com/docs/guides/storage/s3/authentication)                | the region and the project reference |
| Another S3-compatible service (MinIO, RustFS, Garage…)                                        | the endpoint and the region          |

```bash
locdev storage connect r2 --provider r2 --account 0123abcd --key-id KEY_ID < secret.txt
locdev storage test r2 --bucket photos
locdev storage use r2 shop --bucket photos
```

The secret key is encrypted in [LocDev's vault](/docs/environment) and never shown again; the site's processes get it by the environment. Create a key that only opens that bucket. What you delete on this page is deleted from the real service.

A real bucket also needs a CORS rule before a browser can send files to it. The upload code shows the rule, and the local storage doesn't need it. At your host, set the same variables with the production account's values.

## Good to know

- **The size and the type in the link:** the JavaScript and Python code sign both, so another type or a bigger file is refused. The Go SDK signs only the size, and the PHP SDK and Laravel neither. There, check the file after the upload; the code LocDev adds has a function for it (`CheckUpload`, `checkUpload`), and in Laravel use `Storage::mimeType($key)` and `Storage::size($key)`.
- **Only this computer:** the server listens on `127.0.0.1`. A phone on the network or a [tunnel](/docs/tunnels) visitor opens the site, but not the uploads.
- On an HTTPS site, Chrome logs a mixed-content warning for images from `127.0.0.1` and still shows them. Safari and Firefox weren't tested.
- The files are in LocDev's data folder, in `storage/buckets`. Turning the storage off or removing the site doesn't delete them.
- It is a server for development: no versioning, access policies, website hosting or events.
- R2 doesn't take [uploads by HTML form (POST)](https://developers.cloudflare.com/r2/api/s3/presigned-urls/); use the signed `PUT`, as LocDev's code does.
- Cloudinary, Vercel Blob, Azure Blob Storage and Google Cloud Storage's own API don't use the S3 API and aren't covered.
- LocDev's own tests use the local server and the official SDKs. The accounts of the real services follow each one's documentation and weren't tested with a live account.

The port and turning the server off are in [`config.toml`](/docs/configuration), under `[storage]`.
