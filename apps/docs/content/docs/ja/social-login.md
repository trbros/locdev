# ソーシャルログイン

`.test` は公開ドメインではないため、Google などのプロバイダーは `https://shop.test` を戻り先として受け付けません。一方、`http://localhost` は受け付けます。LocDev がそこでログインを受け取り、サイトへ転送するので、「Google でログイン」が `.test` のアドレスで、HTTPS や Cookie もそのままに動きます。

## 実際のプロバイダーを使う

**サイト → 設定 → ソーシャルログイン**、またはターミナルで、コードが使う戻り先のパスを指定します。

```bash
locdev oauth /auth/google/callback --site shop
```

`http://localhost/_locdev/callback/shop/auth/google/callback` のようなアドレスが表示されます。プロバイダーが両者を比べるため、**2 か所**で同じものを使います。

1. プロバイダーのコンソールの、承認済みリダイレクト URI
2. アプリの戻り先の設定（`GOOGLE_REDIRECT_URI`、`redirectUri` など）

ブラウザーは `localhost` に戻り、LocDev がプロバイダーから届いた内容ごと `https://shop.test/auth/google/callback` へ転送します。プロキシが 7080 など別のポートを使う場合は、ポートもアドレスに含まれます。

## アカウントなしで試す

LocDev にはテスト用のプロバイダーもあります。架空の 3 人から選ぶか、好きな名前とメールアドレスでログインできます。登録もキーもインターネットも不要です。アプリに **OpenID Connect** プロバイダーとして設定します。

| 設定                | 値                                                                |
| ------------------- | ----------------------------------------------------------------- |
| Issuer              | `http://localhost/_locdev/login`                                  |
| Discovery           | `http://localhost/_locdev/login/.well-known/openid-configuration` |
| Client ID と secret | 何でも可                                                          |

トークンには本物の署名が付くので、ライブラリは Google のものと同じように検証します。初回ログイン、再訪、キャンセルの確認に使えます。

## 知っておきたいこと

- 本番では公開ドメインを登録し、テスト用プロバイダーは設定から外してください。
- これらのアドレスに届くのはこのパソコンだけで、テスト用プロバイダーはローカルのサイトにしか戻しません。スマートフォンや[トンネル](/docs/tunnels)では公開アドレスを使ってください。
- HTTPS の戻り先しか受け付けないプロバイダーでは使えません。
- OpenID Connect の公式ライブラリとブラウザーで確認しました。Google アカウントでは試していません。
