# Agentes de IA (MCP)

`locdev mcp` permite que un agente de programación vea tus sitios locales: cuáles están en marcha, por qué falla uno, los correos y webhooks que recibió. Es un servidor [Model Context Protocol](https://modelcontextprotocol.io) que el propio agente inicia en tu equipo.

## Conectar el agente

```bash
claude mcp add locdev -- locdev mcp     # Claude Code
codex mcp add locdev -- locdev mcp      # Codex
```

En Cursor, pon esto en `.cursor/mcp.json`. En VS Code, en `.mcp.json` en la raíz del proyecto, que Claude Code también lee:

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

Luego pide, por ejemplo: «¿por qué mi tienda responde 500?» o «envía un evento de checkout de Stripe a mi sitio y corrige lo que falle». Dentro de la carpeta de un sitio, el agente no necesita decir cuál es.

## Qué puede hacer

| Herramientas                                    | Qué dan                                                   |
| ----------------------------------------------- | --------------------------------------------------------- |
| `sites`, `logs`, `requests`                     | los sitios, su salida, peticiones y latencia              |
| `errors`, `error`                               | lo que reunió el [Debug Center](/docs/debug-center)       |
| `emails`, `email`                               | lo que capturó el [Mailbox](/docs/mailbox)                |
| `webhooks`, `webhook`                           | los [webhooks](/docs/webhooks) y las respuestas del sitio |
| `databases`, `database_schema`, `database_rows` | tablas y filas, solo lectura                              |
| `services`, `doctor`                            | bases de datos y cachés, y las comprobaciones de LocDev   |
| `control_site`                                  | inicia, detiene o reinicia un sitio                       |
| `replay_webhook`, `send_webhook`                | envía un webhook al sitio local                           |

Las tres últimas cambian algo. `locdev mcp --read-only` las deja fuera.

No muestra secretos, no abre terminales, no escribe en bases de datos ni borra nada. Un agente que necesite más puede usar el comando `locdev`, donde apruebas cada uno.

> [!IMPORTANT]
> Lo que lee el agente va al servicio de IA que usa, incluidas filas de la base y correos. No conectes un sitio con datos reales de clientes. Los logs, correos y webhooks también llevan texto escrito por otros, que puede intentar dar órdenes al agente: LocDev le indica que los trate como datos, pero revisa lo que hace.

## Si no se conecta

- El agente debe encontrar el comando `locdev`. Si no, usa la ruta completa (`which locdev`, o `where locdev` en Windows).
- Probado con el MCP Inspector oficial. La configuración de cada agente sigue su documentación.
