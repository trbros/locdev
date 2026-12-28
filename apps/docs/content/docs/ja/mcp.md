# AI コーディングエージェント（MCP）

`locdev mcp` を使うと、コーディングエージェントがローカルのサイトを見られます。どれが動いているか、なぜ失敗しているか、受け取ったメールや Webhook などです。エージェント自身がこのパソコンで起動する [Model Context Protocol](https://modelcontextprotocol.io) サーバーです。

## エージェントを接続する

```bash
claude mcp add locdev -- locdev mcp     # Claude Code
codex mcp add locdev -- locdev mcp      # Codex
```

Cursor では `.cursor/mcp.json` に、VS Code ではプロジェクトのルートの `.mcp.json` に次の内容を書きます。後者は Claude Code も読みます。

```json
{
	"mcpServers": {
		"locdev": {
			"type": "stdio",
			"command": "locdev",
			"args": ["mcp"]
		}
	}
}
```

あとは「ショップが 500 を返すのはなぜ？」「Stripe の checkout イベントをサイトに送って、失敗したところを直して」のように頼みます。サイトのフォルダー内では、サイト名を伝える必要はありません。

## できること

| ツール                                          | 内容                                            |
| ----------------------------------------------- | ----------------------------------------------- |
| `sites`、`logs`、`requests`                     | サイト、その出力、リクエストと応答時間          |
| `errors`、`error`                               | [Debug Center](/docs/debug-center) が集めたもの |
| `emails`、`email`                               | [Mailbox](/docs/mailbox) が受け取ったもの       |
| `webhooks`、`webhook`                           | [Webhook](/docs/webhooks) とサイトの応答        |
| `databases`、`database_schema`、`database_rows` | テーブルと行（読み取りのみ）                    |
| `services`、`doctor`                            | データベースとキャッシュ、LocDev 自身の確認     |
| `control_site`                                  | サイトの起動、停止、再起動                      |
| `replay_webhook`、`send_webhook`                | ローカルのサイトに Webhook を送る               |

最後の 3 つは何かを変更します。`locdev mcp --read-only` ではこれらを除きます。

シークレットの表示、ターミナル、データベースへの書き込み、削除はできません。それ以上が必要なエージェントは、あなたが 1 つずつ承認する `locdev` コマンドを使えます。

> [!IMPORTANT]
> エージェントが読んだ内容は、データベースの行やメールも含めて、そのエージェントが使う AI サービスに送られます。実際の顧客データがあるサイトは接続しないでください。ログ、メール、Webhook には他人が書いた文章も含まれ、エージェントに指示しようとすることがあります。LocDev はデータとして扱うよう伝えますが、エージェントの動作は確認してください。

## 接続できないとき

- エージェントが `locdev` コマンドを見つけられる必要があります。見つからない場合は、フルパスを使ってください（`which locdev`、Windows では `where locdev`）。
- 公式の MCP Inspector で確認しました。各エージェントの設定は、それぞれのドキュメントに従っています。
