# Webhooks

Los servicios de pago, GitHub, Slack y otros avisan a tu sitio de lo que pasó con una petición POST, firmada para que tu código sepa quién la envió. LocDev guarda las que recibe cada sitio, comprueba las firmas y las envía de nuevo, para que corrijas el código sin hacer otro pago.

Abre **Herramientas → Webhooks**. Cada uno muestra las cabeceras y el cuerpo, si la firma es correcta y qué respondió el sitio.

## Recibir

- **Del servicio real:** comparte el sitio con un [túnel](/docs/tunnels) y registra la dirección pública con tu ruta, como `https://….trycloudflare.com/webhooks/stripe`. La dirección de un Quick Tunnel cambia en cada inicio. Un túnel que pide un correo a los visitantes también impide la entrada a los servicios.
- **Desde este equipo:** herramientas como `stripe listen --forward-to` pueden enviar a la dirección `.test` del sitio.
- **Sin ningún servicio:** envía un ejemplo: LocDev inventa un evento y lo firma con el secreto del propio sitio.

![Los webhooks que recibió un sitio, con la firma comprobada](screenshot:webhooks)

LocDev reconoce Stripe, GitHub, Mercado Pago, Shopify, Paddle, Slack y [Standard Webhooks](https://www.standardwebhooks.com) (Svix, Clerk, Resend) por sus cabeceras. Para otro servicio, añade su ruta en los ajustes de la página o con `locdev webhook paths /hooks/banco`: se guarda toda petición a ella.

## Enviar de nuevo

El reenvío repite la petición con una firma nueva y la hora actual, porque las firmas antiguas se rechazan. También puedes editar el cuerpo antes; el que llegó queda como estaba.

```bash
locdev webhook list --site tienda
locdev webhook show ID
locdev webhook replay                 # el más reciente
locdev webhook replay ID --body evento.json   # con otro cuerpo
locdev webhook send stripe checkout.session.completed --site tienda
locdev webhook samples                # los eventos que conoce LocDev
```

## Secretos de firma

LocDev lee el secreto del entorno del sitio cuando lo necesita y no guarda copia. Estos nombres se encuentran sin configurar nada:

| Servicio                               | Variable                                                                  |
| -------------------------------------- | ------------------------------------------------------------------------- |
| Stripe                                 | `STRIPE_WEBHOOK_SECRET`                                                   |
| GitHub                                 | `GITHUB_WEBHOOK_SECRET`                                                   |
| Mercado Pago                           | `MERCADO_PAGO_WEBHOOK_SECRET`                                             |
| Shopify                                | `SHOPIFY_WEBHOOK_SECRET`                                                  |
| Paddle                                 | `PADDLE_WEBHOOK_SECRET`                                                   |
| Slack                                  | `SLACK_SIGNING_SECRET`                                                    |
| Standard Webhooks, Svix, Clerk, Resend | `CLERK_WEBHOOK_SIGNING_SECRET`, `RESEND_WEBHOOK_SECRET`, `WEBHOOK_SECRET` |

¿Usas otro nombre? Indícalo en los ajustes de la página o con `locdev webhook secret stripe MI_VARIABLE`. Es el nombre de la variable, nunca el secreto.

## Conviene saber

- Los ejemplos usan ids inventados. Un código que busque el pago en la API del servicio no lo encontrará.
- Se guardan hasta 200 webhooks por sitio, cada uno en un archivo que solo lee tu usuario, porque llevan datos de clientes. `locdev webhook clear` los olvida.
- Los cuerpos de más de 1 MB llegan al sitio, pero no se guardan.
- Las firmas se comprobaron con las bibliotecas oficiales de los servicios, no con cuentas activas.
