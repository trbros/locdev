# Armazenamento de arquivos

Muitos sites enviam arquivos direto do navegador para o Amazon S3, o Cloudflare R2 ou um serviço parecido, e os mostram com **links assinados**: endereços que abrem um arquivo só e param de funcionar depois de um tempo. O LocDev tem um servidor de armazenamento próprio que faz o mesmo no seu computador, para você criar e testar uploads sem conta, sem cobrança e sem internet.

- Ele fala a API do S3 e **confere as assinaturas de verdade** ([AWS Signature Version 4](https://docs.aws.amazon.com/AmazonS3/latest/API/sig-v4-authenticating-requests.html)). Um link vencido, alterado ou de outro site é recusado, como seria em produção.
- Seu site usa o **SDK oficial**. Passar para o serviço real muda o ambiente, não o código.
- Cada site tem as próprias chaves e o próprio bucket.

## Ligar em um site

No app, abra **Ferramentas → Armazenamento**, escolha o site e selecione **LocDev, neste computador**. No terminal:

```bash
locdev storage use local loja
```

Reinicie o site para os processos receberem as variáveis:

| Variável                                                               | O que é                                                                       |
| ---------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`                           | as chaves do site                                                             |
| `AWS_REGION`, `AWS_DEFAULT_REGION`                                     | a região                                                                      |
| `AWS_BUCKET`                                                           | para onde vão os arquivos                                                     |
| `AWS_ENDPOINT_URL_S3`, `AWS_ENDPOINT`                                  | o endereço do servidor (não é definido para o Amazon S3)                      |
| `AWS_USE_PATH_STYLE_ENDPOINT`                                          | `true` quando o bucket vai no caminho                                         |
| `AWS_REQUEST_CHECKSUM_CALCULATION`, `AWS_RESPONSE_CHECKSUM_VALIDATION` | `when_required`: outros serviços podem não conhecer os checksums novos da AWS |
| `FILESYSTEM_DISK`                                                      | `s3`, só no Laravel                                                           |

Os SDKs oficiais [leem o endpoint sozinhos](https://docs.aws.amazon.com/sdkref/latest/guide/feature-ss-endpoints.html). Nada é escrito no `.env` do projeto; com o armazenamento ligado, estas valem no lugar das de mesmo nome que estão lá, e a tela lista quais são.

## Adicionar o código de upload

**Código de upload…** (ou `locdev storage setup loja`) mostra o código para o seu framework e os pacotes oficiais de que ele precisa. Nada é escrito nem instalado antes de você confirmar, e `--dry-run` só mostra. O código é comentado, é do seu projeto e não precisa do LocDev para rodar.

| Projeto                                                   | O que o LocDev faz                                                                            |
| --------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| Next.js (App Router), Nuxt, SvelteKit, Astro              | cria a rota de upload, o código que assina e uma função para a página                         |
| Next.js (Pages Router)                                    | cria o código que assina e mostra a rota para adicionar                                       |
| Express, Fastify, NestJS, Hono, Koa, Elysia, Node.js puro | cria o código que assina e mostra a rota para adicionar                                       |
| Django, Flask, FastAPI                                    | cria o `object_storage.py` e mostra a rota para adicionar                                     |
| Laravel                                                   | configura o disco `s3` pelo ambiente e mostra uma rota com `temporaryUploadUrl`               |
| PHP                                                       | cria o `object_storage.php` e mostra a rota para adicionar                                    |
| Ruby on Rails                                             | mostra a configuração do Active Storage                                                       |
| Go                                                        | cria o pacote `storage` e mostra a rota para adicionar                                        |
| .NET e outras stacks                                      | só as variáveis; ainda não há código do LocDev                                                |
| React, Vue e outros apps sem servidor                     | só as variáveis: links são assinados em um servidor, porque chaves em uma página são públicas |
| WordPress                                                 | só as variáveis: enviar uploads a um bucket é papel de um plugin                              |

Na página, com o código JavaScript:

```js
import { uploadFile } from "../storage/browser.mjs";

const { key, view } = await uploadFile(input.files[0]);
image.src = view; // salve `key` com seus dados e crie um link novo quando precisar
```

> [!IMPORTANT]
> A rota que o LocDev escreve aceita uploads **só com o armazenamento local** (`allowed: isLocal()`). Antes do deploy, coloque ali a sua verificação de login. Até lá, ninguém consegue enviar arquivos em produção.

## Ver os arquivos

**Ferramentas → Armazenamento → Arquivos** mostra o que cada site enviou, por pasta, com prévia de imagens e textos. Dá para enviar e apagar arquivos, e copiar, abrir ou baixar um deles por um link assinado que dura de 1 minuto a 7 dias. **Requisições recentes** mostra o que o servidor respondeu e, quando recusou, o motivo: link vencido, outro tipo, outro tamanho, chave errada.

![Os arquivos do site com prévia e as requisições que o servidor recebeu](screenshot:storage)

```bash
locdev storage files loja --prefix uploads/
locdev storage link uploads/foto.png --site loja --minutes 10
locdev storage put foto.png loja --as uploads/foto.png
locdev storage requests loja
```

## Usar o serviço real

Para testar um site com o serviço real, adicione uma conta em **Ferramentas → Armazenamento → Contas** e escolha-a no site. O bucket já precisa existir.

| Serviço                                                                                       | Além da chave de acesso, precisa de |
| --------------------------------------------------------------------------------------------- | ----------------------------------- |
| [Amazon S3](https://docs.aws.amazon.com/IAM/latest/UserGuide/id_credentials_access-keys.html) | a região                            |
| [Cloudflare R2](https://developers.cloudflare.com/r2/api/tokens/)                             | o ID da conta                       |
| [DigitalOcean Spaces](https://docs.digitalocean.com/products/spaces/how-to/manage-access/)    | a região                            |
| [Backblaze B2](https://www.backblaze.com/docs/cloud-storage-call-the-s3-compatible-api)       | a região                            |
| [Wasabi](https://docs.wasabi.com/docs/creating-a-new-access-key)                              | a região                            |
| [Supabase Storage](https://supabase.com/docs/guides/storage/s3/authentication)                | a região e a referência do projeto  |
| Outro serviço compatível com S3 (MinIO, RustFS, Garage…)                                      | o endpoint e a região               |

```bash
locdev storage connect r2 --provider r2 --account 0123abcd --key-id ID_DA_CHAVE < segredo.txt
locdev storage test r2 --bucket fotos
locdev storage use r2 loja --bucket fotos
```

A chave secreta fica criptografada no [cofre do LocDev](/docs/environment) e não é mostrada de novo; os processos do site a recebem pelo ambiente. Crie uma chave que só abra aquele bucket. O que você apaga nesta tela é apagado no serviço real.

Um bucket real também precisa de uma regra de CORS antes que um navegador possa enviar arquivos para ele. O código de upload mostra a regra, e o armazenamento local não precisa dela. Na sua hospedagem, defina as mesmas variáveis com os valores da conta de produção.

## Bom saber

- **O tamanho e o tipo no link:** o código JavaScript e o Python assinam os dois, então outro tipo ou um arquivo maior é recusado. O SDK de Go assina só o tamanho, e o de PHP e o Laravel, nenhum dos dois. Nesses, confira o arquivo depois do upload; o código que o LocDev adiciona tem uma função para isso (`CheckUpload`, `checkUpload`), e no Laravel use `Storage::mimeType($key)` e `Storage::size($key)`.
- **Só neste computador:** o servidor escuta em `127.0.0.1`. Um celular na rede ou um visitante de um [túnel](/docs/tunnels) abre o site, mas não os uploads.
- Em um site HTTPS, o Chrome registra um aviso de conteúdo misto para imagens de `127.0.0.1` e as mostra mesmo assim. Safari e Firefox não foram testados.
- Os arquivos ficam na pasta de dados do LocDev, em `storage/buckets`. Desligar o armazenamento ou remover o site não os apaga.
- É um servidor para desenvolvimento: não tem versionamento, políticas de acesso, hospedagem de site nem eventos.
- O R2 não aceita [uploads por formulário HTML (POST)](https://developers.cloudflare.com/r2/api/s3/presigned-urls/); use o `PUT` assinado, como faz o código do LocDev.
- Cloudinary, Vercel Blob, Azure Blob Storage e a API própria do Google Cloud Storage não usam a API do S3 e não estão incluídos.
- Os testes do LocDev usam o servidor local e os SDKs oficiais. As contas dos serviços reais seguem a documentação de cada um e não foram testadas com uma conta ativa.

A porta e a opção de desligar o servidor ficam no [`config.toml`](/docs/configuration), em `[storage]`.
