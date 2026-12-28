# ファイルストレージ

多くのサイトは、ファイルをブラウザーから Amazon S3 や Cloudflare R2 などのサービスへ直接送り、**署名付きリンク**で表示します。署名付きリンクは 1 つのファイルだけを開き、一定時間が過ぎると使えなくなるアドレスです。LocDev には同じことをコンピューター上で行う独自のストレージサーバーがあり、アカウントも料金もインターネットもなしでアップロードを作って試せます。

- S3 API に対応し、**署名を実際に検証します** ([AWS Signature Version 4](https://docs.aws.amazon.com/AmazonS3/latest/API/sig-v4-authenticating-requests.html))。期限切れ、改ざん、別サイトのリンクは、本番と同じように拒否されます。
- サイトは**公式 SDK** を使います。実際のサービスに切り替えるときに変わるのは環境変数で、コードは変わりません。
- サイトごとに専用のキーとバケットがあります。

## サイトで有効にする

アプリで **ツール → ストレージ** を開き、サイトを選んで **LocDev（このコンピューター）** を選択します。ターミナルでは:

```bash
locdev storage use local shop
```

サイトを再起動すると、プロセスに次の変数が渡されます。

| 変数                                                                   | 内容                                                                             |
| ---------------------------------------------------------------------- | -------------------------------------------------------------------------------- |
| `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`                           | サイトのキー                                                                     |
| `AWS_REGION`, `AWS_DEFAULT_REGION`                                     | リージョン                                                                       |
| `AWS_BUCKET`                                                           | ファイルの保存先                                                                 |
| `AWS_ENDPOINT_URL_S3`, `AWS_ENDPOINT`                                  | サーバーのアドレス (Amazon S3 では設定しません)                                  |
| `AWS_USE_PATH_STYLE_ENDPOINT`                                          | バケットをパスに入れるとき `true`                                                |
| `AWS_REQUEST_CHECKSUM_CALCULATION`, `AWS_RESPONSE_CHECKSUM_VALIDATION` | `when_required`: 他のサービスは AWS の新しいチェックサムに未対応の場合があります |
| `FILESYSTEM_DISK`                                                      | `s3` (Laravel のみ)                                                              |

公式 SDK は[エンドポイントを自動で読み取ります](https://docs.aws.amazon.com/sdkref/latest/guide/feature-ss-endpoints.html)。プロジェクトの `.env` には何も書き込みません。有効な間は `.env` にある同名の変数より優先され、どれが該当するかは画面に表示されます。

## アップロード用コードを追加する

**アップロード用コード…** (または `locdev storage setup shop`) で、フレームワークに合ったコードと必要な公式パッケージが表示されます。確認するまで何も書き込まず、インストールもしません。`--dry-run` は表示だけです。コードにはコメントが付いており、プロジェクトの一部になります。動かすのに LocDev は不要です。

| プロジェクト                                              | LocDev が行うこと                                                            |
| --------------------------------------------------------- | ---------------------------------------------------------------------------- |
| Next.js (App Router)、Nuxt、SvelteKit、Astro              | アップロード用ルート、署名するコード、ページ用の関数を作成                   |
| Next.js (Pages Router)                                    | 署名するコードを作成し、追加するルートを表示                                 |
| Express、Fastify、NestJS、Hono、Koa、Elysia、素の Node.js | 署名するコードを作成し、追加するルートを表示                                 |
| Django、Flask、FastAPI                                    | `object_storage.py` を作成し、追加するルートを表示                           |
| Laravel                                                   | 環境変数で `s3` ディスクを設定し、`temporaryUploadUrl` を使うルートを表示    |
| PHP                                                       | `object_storage.php` を作成し、追加するルートを表示                          |
| Ruby on Rails                                             | Active Storage の設定を表示                                                  |
| Go                                                        | `storage` パッケージを作成し、追加するルートを表示                           |
| .NET とその他のスタック                                   | 変数のみ。LocDev のコードはまだありません                                    |
| React、Vue などサーバーのないアプリ                       | 変数のみ。ページ内のキーは公開されてしまうため、リンクはサーバーで署名します |
| WordPress                                                 | 変数のみ。バケットへの送信はプラグインの役割です                             |

ページ側 (JavaScript のコード):

```js
import { uploadFile } from "../storage/browser.mjs";

const { key, view } = await uploadFile(input.files[0]);
image.src = view; // `key` をデータと一緒に保存し、必要なときに新しいリンクを作ります
```

> [!IMPORTANT]
> LocDev が書くルートは、**ローカルストレージのときだけ**アップロードを受け付けます (`allowed: isLocal()`)。デプロイの前に、そこへ自分のログイン確認を入れてください。入れるまで、本番では誰もアップロードできません。

## ファイルを見る

**ツール → ストレージ → ファイル** には、各サイトがアップロードしたものがフォルダーごとに表示され、画像とテキストはプレビューできます。ファイルの送信と削除のほか、1 分から 7 日まで有効な署名付きリンクのコピー、表示、ダウンロードができます。**最近のリクエスト** には、サーバーの応答と、拒否した理由 (期限切れ、種類やサイズの違い、キーの誤り) が表示されます。

![サイトのファイルとプレビュー、サーバーが受け取ったリクエスト](screenshot:storage)

```bash
locdev storage files shop --prefix uploads/
locdev storage link uploads/photo.png --site shop --minutes 10
locdev storage put photo.png shop --as uploads/photo.png
locdev storage requests shop
```

## 実際のサービスを使う

実際のサービスで試すには、**ツール → ストレージ → アカウント** でアカウントを追加し、サイトで選択します。バケットは先に作っておく必要があります。

| サービス                                                                                      | アクセスキーのほかに必要なもの  |
| --------------------------------------------------------------------------------------------- | ------------------------------- |
| [Amazon S3](https://docs.aws.amazon.com/IAM/latest/UserGuide/id_credentials_access-keys.html) | リージョン                      |
| [Cloudflare R2](https://developers.cloudflare.com/r2/api/tokens/)                             | アカウント ID                   |
| [DigitalOcean Spaces](https://docs.digitalocean.com/products/spaces/how-to/manage-access/)    | リージョン                      |
| [Backblaze B2](https://www.backblaze.com/docs/cloud-storage-call-the-s3-compatible-api)       | リージョン                      |
| [Wasabi](https://docs.wasabi.com/docs/creating-a-new-access-key)                              | リージョン                      |
| [Supabase Storage](https://supabase.com/docs/guides/storage/s3/authentication)                | リージョンとプロジェクト参照 ID |
| その他の S3 互換サービス (MinIO、RustFS、Garage など)                                         | エンドポイントとリージョン      |

```bash
locdev storage connect r2 --provider r2 --account 0123abcd --key-id KEY_ID < secret.txt
locdev storage test r2 --bucket photos
locdev storage use r2 shop --bucket photos
```

シークレットキーは [LocDev の保管庫](/docs/environment)に暗号化して保存され、再び表示されることはありません。サイトのプロセスには環境変数で渡されます。そのバケットだけを開けるキーを作ってください。この画面で削除したものは、実際のサービスからも削除されます。

実際のバケットへブラウザーから送るには、CORS ルールも必要です。ルールはアップロード用コードの画面に表示されます。ローカルストレージでは不要です。ホスティング先では、同じ変数に本番アカウントの値を設定してください。

## 知っておきたいこと

- **リンクに含まれるサイズと種類:** JavaScript と Python のコードは両方に署名するため、別の種類や大きいファイルは拒否されます。Go の SDK が署名するのはサイズだけで、PHP の SDK と Laravel はどちらにも署名しません。その場合はアップロード後にファイルを確認してください。LocDev が追加するコードにはそのための関数 (`CheckUpload`、`checkUpload`) があり、Laravel では `Storage::mimeType($key)` と `Storage::size($key)` を使います。
- **このコンピューターだけ:** サーバーは `127.0.0.1` で待ち受けます。ネットワーク上のスマートフォンや[トンネル](/docs/tunnels)の訪問者はサイトを開けますが、アップロードには届きません。
- HTTPS のサイトでは、Chrome が `127.0.0.1` の画像に混在コンテンツの警告を記録しますが、画像は表示されます。Safari と Firefox では確認していません。
- ファイルは LocDev のデータフォルダーの `storage/buckets` にあります。ストレージを無効にしても、サイトを削除しても、ファイルは消えません。
- 開発用のサーバーです。バージョニング、アクセスポリシー、ウェブサイトホスティング、イベントはありません。
- R2 は [HTML フォーム (POST) によるアップロード](https://developers.cloudflare.com/r2/api/s3/presigned-urls/)に対応していません。LocDev のコードのように、署名付きの `PUT` を使ってください。
- Cloudinary、Vercel Blob、Azure Blob Storage、Google Cloud Storage 独自の API は S3 API ではないため、対象外です。
- LocDev のテストはローカルサーバーと公式 SDK で行っています。実際のサービスのアカウントは各社のドキュメントに従っていますが、有効なアカウントでは確認していません。

ポートの変更とサーバーの無効化は [`config.toml`](/docs/configuration) の `[storage]` で行います。
