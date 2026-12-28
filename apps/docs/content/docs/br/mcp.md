# Agentes de IA (MCP)

O `locdev mcp` deixa um agente de programação ver seus sites locais: quais estão rodando, por que um falha, os e-mails e webhooks que recebeu. É um servidor [Model Context Protocol](https://modelcontextprotocol.io) que o próprio agente inicia no seu computador.

## Conectar o agente

```bash
claude mcp add locdev -- locdev mcp     # Claude Code
codex mcp add locdev -- locdev mcp      # Codex
```

No Cursor, coloque isto em `.cursor/mcp.json`. No VS Code, em `.mcp.json` na raiz do projeto, que o Claude Code também lê:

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

Depois peça, por exemplo: "por que minha loja responde 500?" ou "envie um evento de checkout do Stripe ao meu site e corrija o que falhar". Dentro da pasta de um site, o agente não precisa dizer qual é.

## O que ele pode fazer

| Ferramentas                                     | O que entregam                                       |
| ----------------------------------------------- | ---------------------------------------------------- |
| `sites`, `logs`, `requests`                     | os sites, a saída deles, requisições e latência      |
| `errors`, `error`                               | o que o [Debug Center](/docs/debug-center) reuniu    |
| `emails`, `email`                               | o que o [Mailbox](/docs/mailbox) capturou            |
| `webhooks`, `webhook`                           | os [webhooks](/docs/webhooks) e as respostas do site |
| `databases`, `database_schema`, `database_rows` | tabelas e linhas, só leitura                         |
| `services`, `doctor`                            | bancos e caches, e as verificações do próprio LocDev |
| `control_site`                                  | inicia, para ou reinicia um site                     |
| `replay_webhook`, `send_webhook`                | envia um webhook ao site local                       |

As três últimas mudam algo. `locdev mcp --read-only` as deixa de fora.

Ele não mostra segredos, não abre terminais, não grava em bancos nem apaga nada. Um agente que precise de mais pode usar o comando `locdev`, em que você aprova cada um.

> [!IMPORTANT]
> O que o agente lê vai para o serviço de IA que ele usa, inclusive linhas do banco e e-mails. Não conecte um site com dados reais de clientes. Logs, e-mails e webhooks também trazem texto escrito por outras pessoas, que pode tentar dar ordens ao agente: o LocDev o orienta a tratá-los como dados, mas revise o que ele faz.

## Se não conectar

- O agente precisa encontrar o comando `locdev`. Se não encontrar, use o caminho completo (`which locdev`, ou `where locdev` no Windows).
- Testado com o MCP Inspector oficial. A configuração de cada agente segue a documentação dele.
