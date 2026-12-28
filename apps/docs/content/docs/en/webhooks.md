# Webhooks

Payment services, GitHub, Slack and others tell your site what happened with a POST request, signed so your code knows who sent it. LocDev keeps the ones each site receives, checks their signatures and sends them again, so you can fix the code without making another payment.

Open **Tools → Webhooks**. Each one shows its headers and body, whether the signature is right and what the site answered.

## Receive one

- **From the real service:** share the site with a [tunnel](/docs/tunnels) and register its public address and your path, like `https://….trycloudflare.com/webhooks/stripe`. The address of a Quick Tunnel changes each time it starts. A tunnel that asks visitors for an email keeps services out too.
- **From this computer:** tools like `stripe listen --forward-to` can send to the site's `.test` address.
- **Without any service:** **Send a sample** makes up an event and signs it with your site's own secret.

![The webhooks a site received, with the signature checked](screenshot:webhooks)

LocDev recognizes Stripe, GitHub, Mercado Pago, Shopify, Paddle, Slack and [Standard Webhooks](https://www.standardwebhooks.com) (Svix, Clerk, Resend) by their headers. For another service, add its path in **Webhook settings** or with `locdev webhook paths /hooks/bank`: every request to it is kept.

## Send it again

**Send again** repeats the request with a new signature and the current time, because services refuse old signatures. **Edit and send** changes the body first, and the one that arrived stays as it was.

```bash
locdev webhook list --site shop
locdev webhook show ID
locdev webhook replay                 # the newest one
locdev webhook replay ID --body event.json   # with another body
locdev webhook send stripe checkout.session.completed --site shop
locdev webhook samples                # the events LocDev knows
```

## Signing secrets

LocDev reads the secret from the site's environment when it needs it and doesn't keep a copy. These names are found without configuration:

| Service                                | Variable                                                                  |
| -------------------------------------- | ------------------------------------------------------------------------- |
| Stripe                                 | `STRIPE_WEBHOOK_SECRET`                                                   |
| GitHub                                 | `GITHUB_WEBHOOK_SECRET`                                                   |
| Mercado Pago                           | `MERCADO_PAGO_WEBHOOK_SECRET`                                             |
| Shopify                                | `SHOPIFY_WEBHOOK_SECRET`                                                  |
| Paddle                                 | `PADDLE_WEBHOOK_SECRET`                                                   |
| Slack                                  | `SLACK_SIGNING_SECRET`                                                    |
| Standard Webhooks, Svix, Clerk, Resend | `CLERK_WEBHOOK_SIGNING_SECRET`, `RESEND_WEBHOOK_SECRET`, `WEBHOOK_SECRET` |

Another name? Set it in **Webhook settings** or with `locdev webhook secret stripe MY_VARIABLE`. It's the variable's name, never the secret itself.

## Good to know

- Samples use made-up ids. Code that looks the payment up in the service's API won't find it.
- Up to 200 webhooks per site are kept, each in a file only your user can read, because they carry customers' data. **Clear** or `locdev webhook clear` forgets them.
- Bodies larger than 1 MB reach the site but aren't kept.
- The signatures were checked against the services' official libraries, not with live accounts.
