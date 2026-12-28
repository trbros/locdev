# AI coding agents (MCP)

`locdev mcp` lets a coding agent see your local sites: which are running, why one is failing, the emails and webhooks it received. It's a [Model Context Protocol](https://modelcontextprotocol.io) server that the agent itself starts on your computer.

## Connect your agent

```bash
claude mcp add locdev -- locdev mcp     # Claude Code
codex mcp add locdev -- locdev mcp      # Codex
```

For Cursor, put this in `.cursor/mcp.json`. For VS Code, in `.mcp.json` at the project's root, which Claude Code reads too:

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

Then ask, for example: "why does my shop answer 500?" or "send a Stripe checkout event to my site and fix what fails". Inside a site's folder the agent doesn't need to name the site.

## What it can do

| Tools                                           | What they give                                        |
| ----------------------------------------------- | ----------------------------------------------------- |
| `sites`, `logs`, `requests`                     | sites, their output, requests and latency             |
| `errors`, `error`                               | what the [Debug Center](/docs/debug-center) collected |
| `emails`, `email`                               | what the [Mailbox](/docs/mailbox) captured            |
| `webhooks`, `webhook`                           | [webhooks](/docs/webhooks) and the site's answers     |
| `databases`, `database_schema`, `database_rows` | tables and rows, read-only                            |
| `services`, `doctor`                            | databases and caches, and LocDev's own checks         |
| `control_site`                                  | starts, stops or restarts a site                      |
| `replay_webhook`, `send_webhook`                | sends a webhook to the local site                     |

The last three change something. `locdev mcp --read-only` leaves them out.

It doesn't show secrets, open terminals, write to databases or delete anything. An agent that needs more can use the `locdev` command, where you approve each one.

> [!IMPORTANT]
> What the agent reads goes to the AI service it uses, database rows and emails included. Don't connect a site that holds real customers' data. Logs, emails and webhooks also hold text written by others, which may try to give the agent orders: LocDev tells it to treat them as data, but review what it does.

## If it doesn't connect

- The agent must find the `locdev` command. If it can't, use its full path (`which locdev`, or `where locdev` on Windows).
- Tested with the official MCP Inspector. The configuration of each agent follows its documentation.
