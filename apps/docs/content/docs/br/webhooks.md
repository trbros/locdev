# Webhooks

Serviços de pagamento, GitHub, Slack e outros avisam seu site do que aconteceu com uma requisição POST, assinada para o seu código saber quem enviou. O LocDev guarda as que cada site recebe, confere as assinaturas e as envia de novo, para você corrigir o código sem fazer outro pagamento.

Abra **Ferramentas → Webhooks**. Cada um mostra os cabeçalhos e o corpo, se a assinatura confere e o que o site respondeu.

## Receber

- **Do serviço real:** compartilhe o site com um [túnel](/docs/tunnels) e cadastre o endereço público com o seu caminho, como `https://….trycloudflare.com/webhooks/stripe`. O endereço de um Quick Tunnel muda a cada início. Um túnel que pede e-mail aos visitantes também barra os serviços.
- **Deste computador:** ferramentas como `stripe listen --forward-to` podem enviar para o endereço `.test` do site.
- **Sem serviço nenhum:** **Enviar exemplo** inventa um evento e o assina com o segredo do próprio site.

![Os webhooks que um site recebeu, com a assinatura conferida](screenshot:webhooks)

O LocDev reconhece Stripe, GitHub, Mercado Pago, Shopify, Paddle, Slack e [Standard Webhooks](https://www.standardwebhooks.com) (Svix, Clerk, Resend) pelos cabeçalhos. Para outro serviço, adicione o caminho em **Configurações de webhooks** ou com `locdev webhook paths /hooks/banco`: toda requisição a ele é guardada.

## Enviar de novo

**Reenviar** repete a requisição com uma assinatura nova e a hora atual, porque assinaturas antigas são recusadas. **Editar e enviar** muda o corpo antes, e o que chegou fica como estava.

```bash
locdev webhook list --site loja
locdev webhook show ID
locdev webhook replay                 # o mais novo
locdev webhook replay ID --body evento.json   # com outro corpo
locdev webhook send stripe checkout.session.completed --site loja
locdev webhook samples                # os eventos que o LocDev conhece
```

## Segredos de assinatura

O LocDev lê o segredo do ambiente do site quando precisa e não guarda cópia. Estes nomes são encontrados sem configurar nada:

| Serviço                                | Variável                                                                  |
| -------------------------------------- | ------------------------------------------------------------------------- |
| Stripe                                 | `STRIPE_WEBHOOK_SECRET`                                                   |
| GitHub                                 | `GITHUB_WEBHOOK_SECRET`                                                   |
| Mercado Pago                           | `MERCADO_PAGO_WEBHOOK_SECRET`                                             |
| Shopify                                | `SHOPIFY_WEBHOOK_SECRET`                                                  |
| Paddle                                 | `PADDLE_WEBHOOK_SECRET`                                                   |
| Slack                                  | `SLACK_SIGNING_SECRET`                                                    |
| Standard Webhooks, Svix, Clerk, Resend | `CLERK_WEBHOOK_SIGNING_SECRET`, `RESEND_WEBHOOK_SECRET`, `WEBHOOK_SECRET` |

Usa outro nome? Informe em **Configurações de webhooks** ou com `locdev webhook secret stripe MINHA_VARIAVEL`. É o nome da variável, nunca o segredo.

## Bom saber

- Os exemplos usam ids inventados. Um código que consulta o pagamento na API do serviço não vai encontrá-lo.
- Ficam guardados até 200 webhooks por site, cada um em um arquivo que só o seu usuário lê, porque trazem dados de clientes. **Limpar** ou `locdev webhook clear` esquece todos.
- Corpos maiores que 1 MB chegam ao site, mas não são guardados.
- As assinaturas foram conferidas com as bibliotecas oficiais dos serviços, não com contas ativas.
