# Subdomínios e wildcards

Todo site responde no próprio domínio (`loja.test`) e, por padrão, em **qualquer subdomínio**: `admin.loja.test`, `api.loja.test`, `cliente1.loja.test`. Esse é o wildcard `*.loja.test`. O proxy repassa o cabeçalho `Host` intacto (mais `X-Forwarded-Host`), então um app multi-tenant descobre o tenant pelo nome.

## Regras

Uma regra manda um subdomínio para outro lugar:

| Destino              | Exemplo                | Uso                                                              |
| -------------------- | ---------------------- | ---------------------------------------------------------------- |
| outra porta          | `api → 127.0.0.1:9000` | uma API que roda fora do LocDev                                  |
| um processo auxiliar | `ws → reverb`          | o servidor de WebSocket do site, na porta que o LocDev deu a ele |
| o próprio site       | `admin → site`         | com o wildcard desligado, liberar só alguns subdomínios          |

O padrão é a parte antes do domínio do site: `api`, `admin.eu` ou um curinga no começo, como `*.tenants`, que vale para **um ou mais níveis** (`acme.tenants`, `a.b.tenants`).

Quando várias regras casam, ganha a mais específica: a exata vence o curinga, e entre curingas vence o de sufixo mais longo. Com `*.tenants`, `vip.tenants` e `*.eu.tenants`, o nome `vip.tenants.loja.test` vai para `vip.tenants`, e `acme.eu.tenants.loja.test` vai para `*.eu.tenants`.

```bash
locdev subdomain add api loja --port 9000
locdev subdomain add '*.tenants' loja
locdev subdomain add ws loja --process reverb
locdev subdomain list loja
locdev subdomain remove api loja
```

No app, a seção fica em **Site → Settings → subdomains**.

## Desligar o wildcard

```bash
locdev subdomain wildcard off loja
```

Com o wildcard desligado, só o domínio do site e os subdomínios com regra respondem. Os outros recebem uma página 404 explicando o motivo.

## HTTPS

O certificado de cada nome é emitido na hora pela CA local, a partir do nome pedido na conexão (SNI). Ele cobre `loja.test`, `*.loja.test` e, para nomes mais fundos, o curinga do nível certo: `cliente1.tenants.loja.test` recebe um certificado com `*.tenants.loja.test`. Um curinga só vale para um nível, por isso `*.loja.test` sozinho não bastaria. A CA só emite para `.test` e `.localhost` (restrição de nome), e confiar nela continua exigindo o seu consentimento (`locdev tls trust`).

WebSockets passam pelo proxy em todos os subdomínios, em HTTP e HTTPS.

## Frameworks que só roteiam por caminho

Laravel, Symfony, Rails, WordPress, ASP.NET Core e Go escolhem a rota pelo nome no endereço. Next.js, Nuxt, SvelteKit, Astro, Express, Django e muitos outros só olham o caminho: `admin.shop.test/users` e `shop.test/users` abrem a mesma página.

![Os arquivos que fazem o app responder aos subdomínios, antes de serem escritos](screenshot:subdomain-files)

Para esses, o LocDev adiciona um pequeno **transporte** ao projeto. Você diz qual caminho corresponde a cada subdomínio, e o app responde com as rotas que já tem:

| Endereço                | Regra                     | Rota no app            |
| ----------------------- | ------------------------- | ---------------------- |
| `admin.shop.test/users` | `admin → /admin`          | `/admin/users`         |
| `acme.shop.test/orders` | `* → /tenants/:subdomain` | `/tenants/acme/orders` |
| `shop.test/users`       | nenhuma                   | `/users`               |

```bash
locdev subdomain setup shop --route admin=/admin --route '*=/tenants/:subdomain' --domain shop.com
locdev subdomain check shop
```

O `setup` mostra cada arquivo antes de escrever e pergunta primeiro (`--dry-run` só mostra). No app, fica em **Site → Configurações → subdomínios → Subdomínios respondidos pelo app**. O código vai para a pasta `subdomains` do projeto (`src/subdomains` no SvelteKit), não tem dependências e **não precisa do LocDev para rodar**: faça o commit, e a produção funciona do mesmo jeito. Um middleware ou hook que você já tem nunca é substituído; você recebe as linhas para adicionar nele.

| Framework                                                  | O que o LocDev faz                                                                         |
| ---------------------------------------------------------- | ------------------------------------------------------------------------------------------ |
| Next.js                                                    | cria o `proxy` (`middleware` até o 15)                                                     |
| Nuxt 3 e 4                                                 | cria um plugin do servidor e as opções do router                                           |
| SvelteKit                                                  | cria o hook `reroute`                                                                      |
| Astro                                                      | cria o middleware; as páginas precisam ser renderizadas sob demanda                        |
| Express, Fastify, NestJS, Hono e outros servidores Node.js | adiciona um import ao arquivo que inicia o servidor                                        |
| Hono, Elysia e outros no Bun, Deno ou Workers              | adiciona o código e mostra como envolver o `fetch`                                         |
| Django, Flask, FastAPI                                     | adiciona o middleware ao `wsgi.py`/`asgi.py` ou logo depois da criação do app              |
| PHP com front controller                                   | adiciona uma linha ao `index.php`                                                          |
| Vue com Vue Router                                         | envolve o history do router                                                                |
| React, Angular e outros apps de navegador                  | adiciona as regras e uma função que diz o subdomínio; escolher as rotas é com o seu código |
| React Router (modo framework), SolidStart, Qwik, RedwoodJS | nada: a parte do navegador discordaria do servidor                                         |
| Sites estáticos (Hugo, Gatsby, HTML)                       | nada: quem faz é a hospedagem, com rewrites por domínio                                    |

Bom saber:

- `www` é o site principal, a não ser que uma regra o cite. Arquivos como `.css` e `.png`, e os do próprio framework (`/_next`…), ficam como estão; `--ignore /webhooks` inclui um caminho nessa lista.
- O app recebe o subdomínio no cabeçalho `x-subdomain`; um enviado pelo visitante é descartado. No SvelteKit e no Astro, leia-o do endereço.
- Links para `/users` e para `/admin/users` funcionam em `admin.shop.test`. No Nuxt e no Vue, use a rota do próprio app (`/admin/users`); a barra de endereço mostra a curta.
- **Não é controle de acesso:** `/admin` continua respondendo no domínio principal. Verifique as permissões no app, e que os dados de um tenant só sejam lidos pelos membros dele.
- Um cookie criado por `admin.shop.com` não é enviado para `shop.com`. Para compartilhar o login, crie o cookie com `Domain=shop.com`.
- Uma regra do LocDev que manda o mesmo subdomínio para uma porta ou processo vem primeiro neste computador.

### Em produção

O transporte só responde o que chega ao app. O domínio também precisa de:

1. **O domínio de produção nas regras** (`--domain shop.com`). Sem ele, só o site principal responde. Endereços de prévia (`…vercel.app`) sempre abrem o site principal.
2. **Um registro DNS wildcard**, `*.shop.com`, ou um registro por subdomínio.
3. **Um certificado para o wildcard.** O Let's Encrypt só o emite com o desafio de DNS.

| Hospedagem       | Para `*.shop.com`                                                                               |
| ---------------- | ----------------------------------------------------------------------------------------------- |
| Vercel           | adicione o domínio wildcard e use os nameservers da Vercel, ou delegue `_acme-challenge` a eles |
| Netlify          | com o Netlify DNS o certificado já cobre os subdomínios; sem ele, envie o seu próprio wildcard  |
| Render, Railway  | adicione o domínio wildcard e crie os CNAMEs que eles mostram, inclusive `_acme-challenge`      |
| Fly.io           | `fly certs add "*.shop.com"` e os registros que ele pedir                                       |
| Servidor próprio | repasse o cabeçalho `Host` (`proxy_set_header Host $host;` no nginx)                            |

Depois, por framework: o Django precisa de `.shop.com` em `ALLOWED_HOSTS`; o SvelteKit com adapter-node precisa do `ORIGIN` sem definir, e uma página com `prerender = true` é buscada pelo servidor no próprio endereço público. A aba **Deploy** e o `locdev deploy analyze` verificam se o transporte está conectado e tem o domínio de produção.

Testado em desenvolvimento e em builds de produção, no Linux, com Next.js 15 e 16, Nuxt 4, SvelteKit 2 e 3 e Astro 7; e rodando Express, Fastify, Koa, NestJS, Hono, Django 6, Flask, FastAPI e PHP 8.3. Nuxt 3, Vue sem Nuxt, Deno, Workers e as hospedagens acima não foram testados por nós.

Fontes, conferidas em 27/12/2026: [Vercel](https://vercel.com/docs/domains/managing-dns-records), [Netlify](https://docs.netlify.com/manage/domains/secure-domains-with-https/https-ssl/), [Render](https://render.com/docs/custom-domains), [Railway](https://docs.railway.com/networking/domains/working-with-domains), [Fly.io](https://fly.io/docs/networking/custom-domain/) e [Let's Encrypt](https://letsencrypt.org/docs/faq/).

## Testar um nome

```bash
locdev route api.loja.test
```

```text
api.loja.test
  ok   dns    127.0.0.1 through LocDev's DNS server
  ok   route  loja: port 9000 (rule api)
  ok   https  served on :443, certificate for loja.test, *.loja.test, …
```

Cada linha é uma etapa separada:

- **dns:** o nome chega a esta máquina? E foi o DNS do LocDev que respondeu?
- **route:** para onde o proxy manda o nome, e se algo responde naquela porta agora.
- **https:** quais nomes o certificado cobre, e se a CA é confiável.

O comando termina com erro quando o DNS ou a rota falham. No app, o mesmo teste fica no fim da seção de subdomínios.
