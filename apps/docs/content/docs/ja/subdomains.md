# サブドメインとワイルドカード

各サイトは自分のドメイン (`shop.test`) で応答し、デフォルトでは**すべてのサブドメイン** (`admin.shop.test`、`api.shop.test`、`client1.shop.test`) でも応答します。これが `*.shop.test` ワイルドカードです。プロキシは `Host` ヘッダーをそのまま渡す (加えて `X-Forwarded-Host`) ので、マルチテナントのアプリは名前からテナントを判別できます。

## ルール

ルールはサブドメインを別の場所に送ります。

| 送り先       | 例                     | 用途                                                       |
| ------------ | ---------------------- | ---------------------------------------------------------- |
| 別のポート   | `api → 127.0.0.1:9000` | LocDev の外で動く API                                      |
| 補助プロセス | `ws → reverb`          | サイトの WebSocket サーバー (LocDev が割り当てたポート)    |
| サイト自身   | `admin → site`         | ワイルドカードをオフにして、一部のサブドメインだけ許可する |

パターンはサイトのドメインより前の部分です。`api`、`admin.eu`、または先頭のワイルドカード (`*.tenants` など) で、ワイルドカードは **1 階層以上** に一致します (`acme.tenants`、`a.b.tenants`)。

複数のルールが一致した場合は、最も具体的なものが優先されます。完全一致はワイルドカードより強く、ワイルドカード同士ではサフィックスが長いほうが優先です。`*.tenants`、`vip.tenants`、`*.eu.tenants` があるとき、`vip.tenants.shop.test` は `vip.tenants` に、`acme.eu.tenants.shop.test` は `*.eu.tenants` に送られます。

```bash
locdev subdomain add api shop --port 9000
locdev subdomain add '*.tenants' shop
locdev subdomain add ws shop --process reverb
locdev subdomain list shop
locdev subdomain remove api shop
```

アプリでは **Site → Settings → subdomains** にあります。

## ワイルドカードをオフにする

```bash
locdev subdomain wildcard off shop
```

ワイルドカードをオフにすると、応答するのはサイトのドメインとルールのあるサブドメインだけです。ほかは理由を説明する 404 ページになります。

## HTTPS

各名前の証明書は、接続で要求された名前 (SNI) をもとに、ローカル CA がその場で発行します。`shop.test`、`*.shop.test` をカバーし、深い名前には適切な階層のワイルドカードを使います。`client1.tenants.shop.test` には `*.tenants.shop.test` を含む証明書が発行されます。ワイルドカードは 1 階層しかカバーしないので、`*.shop.test` だけでは足りません。CA が発行するのは `.test` と `.localhost` だけ (名前制約) で、CA を信頼するには引き続きあなたの同意が必要です (`locdev tls trust`)。

WebSocket はすべてのサブドメインで、HTTP でも HTTPS でもプロキシを通ります。

## パスでしかルーティングしないフレームワーク

Laravel、Symfony、Rails、WordPress、ASP.NET Core、Go は、アドレスの名前でルートを選べます。Next.js、Nuxt、SvelteKit、Astro、Express、Django など多くのフレームワークはパスしか見ないため、`admin.shop.test/users` と `shop.test/users` は同じページになります。

![アプリがサブドメインに応答するためのファイル(書き込む前の確認)](screenshot:subdomain-files)

そのようなフレームワークのために、LocDev はプロジェクトに小さな**トランスポート**を追加します。サブドメインごとにパスを決めると、アプリが既存のルートで応答します。

| アドレス                | ルール                    | アプリのルート         |
| ----------------------- | ------------------------- | ---------------------- |
| `admin.shop.test/users` | `admin → /admin`          | `/admin/users`         |
| `acme.shop.test/orders` | `* → /tenants/:subdomain` | `/tenants/acme/orders` |
| `shop.test/users`       | なし                      | `/users`               |

```bash
locdev subdomain setup shop --route admin=/admin --route '*=/tenants/:subdomain' --domain shop.com
locdev subdomain check shop
```

`setup` は書き込む前にすべてのファイルを表示し、確認を求めます(`--dry-run` は表示だけ)。アプリでは**サイト → 設定 → サブドメイン → アプリが応答するサブドメイン**にあります。コードはプロジェクトの `subdomains` フォルダー(SvelteKit では `src/subdomains`)に入り、依存関係はなく、**動作に LocDev は不要**です。コミットすれば本番でも同じように動きます。既存のミドルウェアやフックは置き換えず、追加する行を示します。

| フレームワーク                                                  | LocDev がすること                                                        |
| --------------------------------------------------------------- | ------------------------------------------------------------------------ |
| Next.js                                                         | `proxy` を作成(15 までは `middleware`)                                   |
| Nuxt 3 と 4                                                     | サーバープラグインとルーターのオプションを作成                           |
| SvelteKit                                                       | `reroute` フックを作成                                                   |
| Astro                                                           | ミドルウェアを作成。ページはオンデマンドレンダリングが必要               |
| Express、Fastify、NestJS、Hono などの Node.js サーバー          | サーバーを起動するファイルに import を 1 行追加                          |
| Bun、Deno、Workers 上の Hono、Elysia など                       | コードを追加し、`fetch` の包み方を示す                                   |
| Django、Flask、FastAPI                                          | `wsgi.py`/`asgi.py`、またはアプリ作成の直後にミドルウェアを追加          |
| フロントコントローラーのある PHP                                | `index.php` に 1 行追加                                                  |
| Vue と Vue Router                                               | ルーターの history を包む                                                |
| React、Angular などのブラウザーアプリ                           | ルールとサブドメインを返す関数を追加。ルートの選択はアプリのコードで行う |
| React Router(フレームワークモード)、SolidStart、Qwik、RedwoodJS | なし。ブラウザー側とサーバーが食い違うため                               |
| 静的サイト(Hugo、Gatsby、HTML)                                  | なし。ホスティング側でドメイン別のリライトを設定する                     |

知っておくこと:

- `www` は、ルールで指定しない限りメインサイトです。`.css` や `.png` などのファイルと、フレームワーク自身のファイル(`/_next` など)はそのままです。`--ignore /webhooks` でパスを追加できます。
- アプリは `x-subdomain` ヘッダーでサブドメインを受け取ります。訪問者が送ったものは破棄されます。SvelteKit と Astro ではアドレスから読み取ってください。
- `admin.shop.test` では `/users` へのリンクも `/admin/users` へのリンクも動きます。Nuxt と Vue ではアプリ自身のルート(`/admin/users`)にリンクしてください。アドレスバーには短いほうが表示されます。
- **アクセス制御ではありません。** `/admin` はメインドメインでも応答します。権限と、テナントのデータがそのメンバーだけに読まれることは、アプリで確認してください。
- `admin.shop.com` が設定した Cookie は `shop.com` には送られません。ログインを共有するには `Domain=shop.com` を付けます。
- 同じサブドメインをポートやプロセスに送る LocDev のルールがあると、このパソコンではそちらが優先されます。

### 本番環境

トランスポートが応答するのは、アプリに届いたリクエストだけです。ドメイン側には次のものも必要です。

1. **ルールに本番ドメイン**(`--domain shop.com`)。ないとメインサイトしか応答しません。プレビューのアドレス(`…vercel.app`)は常にメインサイトを開きます。
2. **ワイルドカードの DNS レコード** `*.shop.com`、またはサブドメインごとのレコード。
3. **ワイルドカードの証明書。** Let's Encrypt は DNS チャレンジでのみ発行します。

| ホスティング    | `*.shop.com` の設定                                                                                |
| --------------- | -------------------------------------------------------------------------------------------------- |
| Vercel          | ワイルドカードドメインを追加し、Vercel のネームサーバーを使うか、`_acme-challenge` を委任する      |
| Netlify         | Netlify DNS なら証明書がサブドメインも対象。それ以外は自分のワイルドカード証明書をアップロードする |
| Render、Railway | ワイルドカードドメインを追加し、表示される CNAME(`_acme-challenge` を含む)を作成する               |
| Fly.io          | `fly certs add "*.shop.com"` と、求められるレコード                                                |
| 自分のサーバー  | `Host` ヘッダーを渡す(nginx では `proxy_set_header Host $host;`)                                   |

フレームワーク別には、Django は `ALLOWED_HOSTS` に `.shop.com` が必要です。SvelteKit の adapter-node では `ORIGIN` を設定しないでください。`prerender = true` のページは、サーバーが自分の公開アドレスから取得します。**Deploy** タブと `locdev deploy analyze` は、トランスポートが接続済みか、本番ドメインがあるかを確認します。

Linux で、Next.js 15 と 16、Nuxt 4、SvelteKit 2 と 3、Astro 7 を開発モードと本番ビルドで検証し、Express、Fastify、Koa、NestJS、Hono、Django 6、Flask、FastAPI、PHP 8.3 を実際に動かして検証しました。Nuxt 3、Nuxt なしの Vue、Deno、Workers、上記のホスティングは検証していません。

出典(2026-12-27 に確認): [Vercel](https://vercel.com/docs/domains/managing-dns-records)、[Netlify](https://docs.netlify.com/manage/domains/secure-domains-with-https/https-ssl/)、[Render](https://render.com/docs/custom-domains)、[Railway](https://docs.railway.com/networking/domains/working-with-domains)、[Fly.io](https://fly.io/docs/networking/custom-domain/)、[Let's Encrypt](https://letsencrypt.org/docs/faq/)。

## 名前をテストする

```bash
locdev route api.shop.test
```

```text
api.shop.test
  ok   dns    127.0.0.1 through LocDev's DNS server
  ok   route  shop: port 9000 (rule api)
  ok   https  served on :443, certificate for shop.test, *.shop.test, …
```

各行は別々の段階です。

- **dns:** 名前がこのマシンに届くか。応答したのは LocDev の DNS か。
- **route:** プロキシが名前をどこに送るか、そのポートで今何かが応答しているか。
- **https:** 証明書がどの名前をカバーするか、CA が信頼されているか。

DNS かルートが失敗すると、コマンドはエラーで終了します。アプリでは、同じテストがサブドメインのセクションの最後にあります。
