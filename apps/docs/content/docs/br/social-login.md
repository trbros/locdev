# Login social

O Google e outros provedores recusam `https://loja.test` como endereço de retorno, porque `.test` não é um domínio público. Mas aceitam `http://localhost`. O LocDev recebe o login ali e o encaminha ao seu site, então "Entrar com o Google" funciona no endereço `.test`, com HTTPS e cookies como sempre.

## Com o provedor real

Em **Site → Configurações → login social**, ou no terminal, informe o caminho de retorno que o seu código usa:

```bash
locdev oauth /auth/google/callback --site loja
```

O LocDev mostra um endereço como `http://localhost/_locdev/callback/loja/auth/google/callback`. Use-o nos **dois** lugares, porque o provedor compara:

1. no console do provedor, como URI de redirecionamento autorizado;
2. na configuração de retorno do seu app (`GOOGLE_REDIRECT_URI`, `redirectUri`…).

O navegador volta para o `localhost` e o LocDev o encaminha para `https://loja.test/auth/google/callback`, com tudo o que o provedor enviou. Se o proxy usa outra porta, como a 7080, ela faz parte do endereço.

## Sem conta nenhuma

O LocDev também tem um provedor de teste, com três pessoas inventadas para escolher, ou qualquer nome e e-mail. Não precisa de cadastro, chaves nem internet. Configure-o no seu app como um provedor **OpenID Connect**:

| Configuração       | Valor                                                             |
| ------------------ | ----------------------------------------------------------------- |
| Issuer             | `http://localhost/_locdev/login`                                  |
| Discovery          | `http://localhost/_locdev/login/.well-known/openid-configuration` |
| Client ID e secret | quaisquer                                                         |

Os tokens são assinados de verdade, então a sua biblioteca os confere como faria com os do Google. Serve para testar o primeiro login, um usuário que volta e um que cancela.

## Bom saber

- Em produção, cadastre o seu domínio público e deixe o provedor de teste fora da configuração.
- Só este computador alcança esses endereços, e o provedor de teste só devolve pessoas a sites locais. No celular ou por um [túnel](/docs/tunnels), use o endereço público.
- Um provedor que só aceita retorno em HTTPS não aceita este.
- Testado com uma biblioteca oficial de OpenID Connect e o navegador, não com uma conta do Google.
