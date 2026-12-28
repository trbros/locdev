# Webhook

決済サービス、GitHub、Slack などは、起きたことを署名付きの POST リクエストでサイトに知らせます。LocDev は各サイトが受け取った Webhook を保存し、署名を確認して、もう一度送れます。支払いをやり直さずにコードを直せます。

**ツール → Webhook** を開くと、それぞれのヘッダー、本文、署名が正しいか、サイトの応答を確認できます。

## 受け取る

- **実際のサービスから:** [トンネル](/docs/tunnels)でサイトを共有し、公開アドレスに自分のパスを付けて登録します（例: `https://….trycloudflare.com/webhooks/stripe`）。Quick Tunnel のアドレスは起動のたびに変わります。訪問者にメールアドレスを求めるトンネルには、サービスも入れません。
- **このパソコンから:** `stripe listen --forward-to` などのツールは、サイトの `.test` アドレスに送れます。
- **サービスなしで:** サンプルを送ると、LocDev が架空のイベントを作り、サイト自身のシークレットで署名します。

![サイトが受け取った Webhook と署名の確認結果](screenshot:webhooks)

LocDev は Stripe、GitHub、Mercado Pago、Shopify、Paddle、Slack、[Standard Webhooks](https://www.standardwebhooks.com)（Svix、Clerk、Resend）をヘッダーで見分けます。ほかのサービスは、ページの設定か `locdev webhook paths /hooks/bank` でパスを追加すると、そこへのリクエストをすべて保存します。

## もう一度送る

古い署名は拒否されるため、再送では現在時刻で新しく署名します。本文を編集してから送ることもでき、届いたものはそのまま残ります。

```bash
locdev webhook list --site shop
locdev webhook show ID
locdev webhook replay                 # 最新のもの
locdev webhook replay ID --body event.json   # 別の本文で
locdev webhook send stripe checkout.session.completed --site shop
locdev webhook samples                # LocDev が知っているイベント
```

## 署名シークレット

LocDev は必要なときにサイトの環境変数からシークレットを読み、コピーは保存しません。次の名前は設定なしで見つかります。

| サービス                               | 変数                                                                      |
| -------------------------------------- | ------------------------------------------------------------------------- |
| Stripe                                 | `STRIPE_WEBHOOK_SECRET`                                                   |
| GitHub                                 | `GITHUB_WEBHOOK_SECRET`                                                   |
| Mercado Pago                           | `MERCADO_PAGO_WEBHOOK_SECRET`                                             |
| Shopify                                | `SHOPIFY_WEBHOOK_SECRET`                                                  |
| Paddle                                 | `PADDLE_WEBHOOK_SECRET`                                                   |
| Slack                                  | `SLACK_SIGNING_SECRET`                                                    |
| Standard Webhooks, Svix, Clerk, Resend | `CLERK_WEBHOOK_SIGNING_SECRET`, `RESEND_WEBHOOK_SECRET`, `WEBHOOK_SECRET` |

別の名前を使う場合は、ページの設定か `locdev webhook secret stripe MY_VARIABLE` で指定します。指定するのは変数の名前で、シークレットそのものではありません。

## 知っておきたいこと

- サンプルの ID は架空です。サービスの API で支払いを照会するコードでは見つかりません。
- サイトごとに最大 200 件を保存します。顧客のデータを含むため、あなたのユーザーだけが読めるファイルに置かれます。`locdev webhook clear` で消せます。
- 1 MB を超える本文はサイトには届きますが、保存されません。
- 署名は各サービスの公式ライブラリで確認しました。実際のアカウントでは試していません。
