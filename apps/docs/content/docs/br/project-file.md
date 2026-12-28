# Arquivo do projeto (locdev.toml)

Um `locdev.toml` na raiz do repositório diz como o projeto roda: versões, serviços, processos e os comandos que o preparam. Faça o commit dele, e quem clonar o projeto o põe no ar com um comando:

```bash
git clone https://github.com/acme/loja && cd loja
locdev setup
```

O `locdev setup` mostra tudo antes e pergunta. Depois cadastra o site, cria o `.env` quando não existe, inicia os serviços e roda os comandos de preparo em um terminal, onde você pode responder às perguntas deles. No app, a **Visão geral** de um site com esse arquivo tem o botão **Preparar**.

> [!IMPORTANT]
> Os comandos vêm do repositório e rodam com o seu usuário. Leia-os como leria os scripts dele. O `--yes` pula a pergunta: use só com um repositório em que você confia.

## Criar o arquivo

**Gerar um locdev.toml deste site**, ou `locdev setup --save` na pasta dele, escreve o arquivo com as configurações atuais. Um arquivo que já existe nunca é substituído. À mão:

```toml
name = "loja"
command = "php artisan serve --port={port}"
php = "8.4"
node = "22"
secure = true
env = ".env.example"
setup = ["composer install", "php artisan key:generate", "php artisan migrate --seed"]

[tools]
pnpm = "9"

[services]
postgres = "17"
redis = "*"

[processes]
queue = "php artisan queue:work"
```

| Chave         | O que é                                                      |
| ------------- | ------------------------------------------------------------ |
| `name`        | o nome do site: `loja` responde em `https://loja.test`       |
| `command`     | o servidor de desenvolvimento; `{port}` vira a porta do site |
| `php`, `node` | as versões que o projeto usa                                 |
| `secure`      | `true`: só HTTPS                                             |
| `env`         | o arquivo copiado para `.env` quando não há um               |
| `setup`       | comandos que preparam um clone novo, em ordem                |
| `[tools]`     | versões de pnpm, Yarn, Composer e outros                     |
| `[services]`  | bancos e caches; `"*"` aceita qualquer versão                |
| `[processes]` | o que mais roda com o site, como filas                       |

Toda chave é opcional, e uma desconhecida é recusada com uma mensagem, para um erro de digitação não passar despercebido.

## Bom saber

- Não coloque senhas nem chaves aqui: o arquivo vai para o repositório. Use o `.env` ou os [secrets](/docs/environment).
- Um serviço que não está instalado é apontado: instale-o em **Serviços** e prepare de novo.
- Um `.env` que já existe nunca é alterado.
