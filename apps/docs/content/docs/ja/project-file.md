# プロジェクトファイル（locdev.toml）

リポジトリのルートに置く `locdev.toml` は、プロジェクトの動かし方を表します。バージョン、サービス、プロセス、準備のコマンドです。コミットしておけば、クローンした人は 1 つのコマンドで動かせます。

```bash
git clone https://github.com/acme/shop && cd shop
locdev setup
```

`locdev setup` は内容をすべて表示してから確認します。その後、サイトを登録し、`.env` がなければ作り、サービスを起動して、準備のコマンドをターミナルで実行します。コマンドからの質問にはそこで答えられます。アプリでは、このファイルがあるサイトの**概要**に**セットアップ**ボタンが表示されます。

> [!IMPORTANT]
> コマンドはリポジトリのもので、あなたのユーザーとして実行されます。スクリプトと同じように、内容を読んでから実行してください。`--yes` は確認を省くため、信頼できるリポジトリだけで使ってください。

## ファイルを作る

サイトのフォルダーで `locdev setup --save` を実行するか、**概要**のボタンを使うと、現在の設定からファイルを書き出します。既存のファイルは置き換えません。手で書く場合の例:

```toml
name = "shop"
command = "php artisan serve --port={port}"
php = "8.4"
node = "22"
secure = true
env = ".env.example"
setup = ["composer install", "php artisan key:generate", "php artisan migrate --seed"]

[tools]
pnpm = "9"

[services]
postgres = "17"
redis = "*"

[processes]
queue = "php artisan queue:work"
```

| キー          | 内容                                                   |
| ------------- | ------------------------------------------------------ |
| `name`        | サイト名。`shop` は `https://shop.test` で開きます     |
| `command`     | 開発サーバー。`{port}` はサイトのポートになります      |
| `php`、`node` | プロジェクトが使うバージョン                           |
| `secure`      | `true` で HTTPS のみ                                   |
| `env`         | `.env` がないときにコピーするファイル                  |
| `setup`       | クローン直後の準備コマンド（順番どおり）               |
| `[tools]`     | pnpm、Yarn、Composer などのバージョン                  |
| `[services]`  | データベースとキャッシュ。`"*"` はどのバージョンでも可 |
| `[processes]` | キューなど、サイトと一緒に動かすもの                   |

キーはすべて省略できます。知らないキーはメッセージ付きで拒否されるので、入力ミスに気づけます。

## 知っておきたいこと

- このファイルはリポジトリに入るため、パスワードやキーは書かないでください。`.env` か[シークレット](/docs/environment)を使います。
- インストールされていないサービスは表示されます。アプリのサービス画面でインストールし、もう一度セットアップしてください。
- 既存の `.env` は変更されません。
