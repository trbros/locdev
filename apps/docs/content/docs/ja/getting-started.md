# クイックスタート

## 1. デーモンを起動する

アプリは開くときに自動で起動します。ターミナルからは次のとおりです。

```bash
locdev start
locdev status
```

```text
● daemon running  pid 41628 · up 3s
  version   0.23.0 (protocol 2)
  projects  0 registered, 0 running
  proxy     127.0.0.1:80 · *.localhost
  dns       127.0.0.1:10053 · *.test not resolving
  https     127.0.0.1:443 · CA not trusted (locdev tls trust)
```

初回は `locdev start` がコンピューターもチェックし、残っている設定を表示します。

```text
First time here. To get this computer ready:

i Local CA           not trusted yet, so browsers warn on https://
                     → locdev tls trust
i .test resolver     not set up yet; http://<site>.localhost works meanwhile
                     → locdev dns install
i Sites from Herd    4 folders in /Users/ana/Herd; LocDev can serve them where they are, without changing the files
                     → locdev park /Users/ana/Herd
```

`locdev doctor --fix` は、変更のたびに確認しながらこれらを順に進めます。アプリでは、同じ手順がダッシュボードにあります。

![最初のステップ: 完了したもの、残っているもの、それぞれのボタン。](screenshot:first-steps)

> [!TIP]
> Laragon、Herd、Valet、XAMPP を使っていましたか? LocDev はそのプロジェクトを見つけて、今の場所のまま配信します: [移り方](/docs/parked-folders#laragonherdvaletxampp-から移る)。

## 2. プロジェクトを登録する

プロジェクトのフォルダー内で実行します。

```bash
locdev add . --start
```

LocDev はプロジェクトの種類を検出し、開発サーバーのコマンドを提案し、空いているポート (8100 から) を選んでサイトを起動します。アプリでは `Ctrl` `N` か **+** ボタンを使います。

![サイトの追加: 必須なのはフォルダーだけです。](screenshot:add-site)

## 3. ブラウザーで開く

インストール直後から、サイトは `http://名前.localhost` で応答します。ブラウザーは `*.localhost` を自分で解決するので、設定は不要です。

警告なしの HTTPS で `名前.test` を使うには、2 つの設定を一度だけ行います。

```bash
locdev dns install   # *.test を LocDev に解決させる
locdev tls trust     # システムとブラウザーがローカル CA を信頼する
```

どちらのコマンドも、実行する内容を正確に表示してから確認を求めます。[プロキシと DNS](/docs/domains) と [HTTPS](/docs/https) を参照してください。

## 4. 環境を確認する

```bash
locdev doctor
```

`doctor` はポート (と使用中のプログラム)、フォルダーの権限、`.test` ドメイン、HTTPS、ランタイムをチェックし、それぞれ解決するコマンドを示します。`locdev doctor --fix` は、確認しながらそのコマンドを実行します。[トラブルシューティング](/docs/doctor)を参照してください。

## 次のステップ

チュートリアルを 1 つ選んで、最初から最後まで進めてみましょう。

- [Laravel サイトをゼロから](/docs/tutorial-laravel): LocDev がダウンロードする PHP、新規プロジェクト、HTTPS、Mailbox。
- [既存の Node.js プロジェクト](/docs/tutorial-node): フォルダー、Node.js のバージョン、見せるためのトンネル。
- [プロジェクトごととターミナルのバージョン](/docs/tutorial-versions): インストール、固定、ターミナルでのデフォルト。
