# Histórico de alterações

[English](CHANGELOG.md) · [Português (Brasil)](CHANGELOG.pt-BR.md) · [Español](CHANGELOG.es.md) · [日本語](CHANGELOG.ja.md)

A primeira versão pública do LocDev é a versão inicial 0.19.0: app desktop 0.19.0 com daemon e CLI 0.18.0. As versões de 0.1.0 até ela passaram por testes internos e com usuários selecionados e estão reunidas nesta versão inicial. A partir daqui, cada release recebe sua própria entrada.

O daemon/CLI e o app desktop têm numeração separada: mudanças somente na interface ou no shell alteram a versão do app; mudanças no daemon ou na CLI alteram a versão deles. O título identifica ambas quando são diferentes.

O formato segue [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/). Seções: Adicionado, Alterado, Corrigido, Segurança e Mudanças incompatíveis. A disponibilidade dos instaladores depende das [releases publicadas](https://github.com/trbros/locdev/releases). [Documentação completa](https://locdev.app/pt-BR/docs).

## [0.24.2] - 2027-01-02

App 0.24.2 com daemon e CLI 0.23.0.

### Segurança

- Atualizamos as duas versões de `zbus` usadas pelas dependências Rust para
  **5.19.3** e **6.12.0** para corrigir a vulnerabilidade identificada no
  alerta `RUSTSEC-2026-0752`.
- Atualizamos `js-yaml` de 4.3.2 para **4.3.3** no `pnpm-lock.yaml`
  do app desktop.
- No código JavaScript de `@locdev/subdomains`, a remoção de barras no fim
  do caminho agora leva tempo linear, mesmo em caminhos com sequências
  longas de barras.

### Alterado

- As auditorias de dependências do app desktop e do site de documentação
  agora rodam em uma tarefa separada da CI. Ambas podem ser executadas
  mesmo se a verificação de Rust falhar.
- Adicionamos um guia de contribuição, um código de conduta, créditos aos
  colaboradores, formulários para abrir issues e uma lista de verificação
  para pull requests.

### Corrigido

- O verificador de traduções do desktop agora usa serialização JSON para
  tratar textos entre aspas simples. Os testes da documentação verificam se
  os links dos READMEs usam HTTPS e apontam para o domínio e o caminho
  corretos da documentação.

## [0.24.1] - 2026-12-30

App 0.24.1 com daemon e CLI 0.23.0.

### Corrigido

- **Atualizar a CLI avulsa no Windows** não falha mais no meio quando o daemon
  demora um pouco para encerrar: o script de instalação espera por ele.

## [0.24.0] - 2026-12-30

App 0.24.0 com daemon e CLI 0.23.0.

### Adicionado

- **Notificação do sistema quando sai uma versão nova**, mesmo com o app
  fechado, e também para releases que só mudam o app.
- **Atualizar agora**: o aviso mostrado quando o LocDev abre atualiza com um
  clique. Ele baixa a versão nova com os sites no ar, para os sites e o
  daemon, instala, abre o LocDev de novo e inicia exatamente o que estava
  rodando. Se a instalação falhar, tudo volta na versão que você tinha.

### Alterado

- O LocDev procura versões novas toda vez que abre e a cada 6 horas, em vez
  de uma vez por dia.

### Corrigido

- Windows: bancos de dados e outros serviços cujo programa ou pasta vai entre
  aspas (`C:\Program Files\…`) agora iniciam, em vez de falhar na hora.
- MySQL: o endereço que o LocDev mostra (`root` em `127.0.0.1`) conecta. Antes,
  o servidor recusava.

### Segurança

- A biblioteca de D-Bus que o LocDev usa no Linux não falha mais nem esgota a
  memória quando outro programa manda uma mensagem forjada (RUSTSEC-2026-0740
  e RUSTSEC-2026-0741).

## [0.23.0] - 2026-12-29

App 0.23.0 com daemon e CLI 0.22.0.

### Adicionado

- **Subdomínios para frameworks que não têm suporte**: Next.js, Nuxt,
  SvelteKit, Astro, Express, Fastify, NestJS, Django, Flask, FastAPI, PHP e
  outros podem responder `admin.shop.test/users` com a própria rota
  `/admin/users`, e `acme.shop.test` com `/tenants/acme`. O LocDev adiciona um
  pequeno código ao projeto, depois de mostrá-lo, e ele funciona igual em
  produção, sem o LocDev e sem nenhuma dependência. Em Site → Configurações →
  subdomínios, ou `locdev subdomain setup`.
- **Subdomínios nas verificações de deploy**: a aba Deploy avisa quando eles
  não estão conectados ao app ou não têm domínio de produção.
- **Armazenamento de arquivos no seu computador**: Ferramentas → Armazenamento
  ou `locdev storage` ligam um servidor compatível com S3 que confere as
  assinaturas de verdade, então uploads e links assinados funcionam sem conta.
  A tela mostra os arquivos de cada site, com prévia, links assinados e o motivo
  de uma requisição ter sido recusada.
- **Código de upload para o seu framework**: o LocDev mostra e depois adiciona o
  código que assina os uploads, com o SDK oficial, para Next.js, Nuxt,
  SvelteKit, Astro, servidores Node.js, Django, Flask, FastAPI, Laravel, PHP,
  Rails e Go. Ele funciona igual em produção, sem o LocDev.
- **Amazon S3, Cloudflare R2, DigitalOcean Spaces, Backblaze B2, Wasabi,
  Supabase e outros serviços compatíveis com S3**: salve uma conta e use-a em um
  site. A chave secreta fica criptografada no cofre, e o site a recebe pelo
  ambiente.
- **Buscar e instalar pacotes**: a aba Dependências e `locdev deps add` buscam
  nos registros oficiais (npm, Packagist, PyPI, RubyGems, crates.io, NuGet, Go)
  e mostram o que cada um consegue verificar, as vulnerabilidades conhecidas e o
  comando exato antes de instalar. Pacotes denunciados como malware são
  recusados.
- **Webhooks**: Ferramentas → Webhooks e `locdev webhook` mostram o que cada
  site recebeu de Stripe, GitHub, Mercado Pago, Shopify, Paddle, Slack e
  Standard Webhooks (Svix, Clerk, Resend), conferem a assinatura e reenviam,
  editado ou não, com uma nova e válida. Os exemplos dispensam conta.
- **LocDev no celular**: o LocDev Mobile, o app para Android que chega em breve
  ao Google Play, pareia por QR code pela rede local, com criptografia, e
  mostra, inicia e para projetos. Guarda vários computadores e se reconecta
  sozinho quando o LocDev abre. Com acesso completo, também tem um terminal com
  os shells do computador, editor de código, prévia de imagens e Markdown,
  bancos de dados, processos, atualização de pacotes, Git, GitHub, erros do
  Debug Center, backups dos serviços, diagnóstico, link público e webhooks.
  Desligado até você ligar, em Configurações → Celular ou `locdev mobile`.
- **`locdev mcp`**: Claude Code, Cursor, Codex, VS Code e outros agentes veem
  seus sites, erros, e-mails, webhooks e linhas do banco, sem segredos nem
  gravação em bancos.
- **Um banco para cada branch**: um worktree novo pode receber a própria cópia
  do banco PostgreSQL, MySQL, MariaDB ou SQLite local, removida com ele
  (`locdev git worktree add --copy-db`).
- **`locdev.toml` e `locdev setup`**: faça o commit de como o projeto roda, e um
  clone vira um site no ar com um comando, mostrado antes de rodar.
- **Login social em `.test`**: um endereço de retorno em `localhost` que o
  Google e outros aceitam, encaminhado ao site, e um provedor de login de
  teste que dispensa conta (`locdev oauth`).

### Corrigido

- **A aba Ambiente de um site** não falha mais com "undefined is not an
  object" quando o site tem variáveis compartilhadas e nenhuma desativada. As
  configurações do site também não falham mais com os subdomínios desligados
  e sem regras.
- **Compilar o código-fonte**: `pnpm tauri dev` não desiste mais enquanto o
  daemon compila pela primeira vez, abre a própria janela mesmo com o LocDev
  instalado em execução e funciona no terminal do VS Code em snap. `pnpm tauri
  build` gera os instaladores sem a chave das atualizações.

## [0.22.0] - 2026-12-27

App 0.22.0 com daemon e CLI 0.21.0.

### Adicionado

- **Um endereço para o que já roda em uma porta**: um contêiner do Docker ou
  um servidor iniciado no terminal abre em um endereço `.test` com HTTPS, sem
  o LocDev precisar rodá-lo. O número funciona sozinho (`https://8001.test`),
  e Ferramentas → Portas locais ou `locdev forward 8001 shop` dão um nome a
  ele. A lista de portas abertas mostra o nome de cada contêiner ou programa.
- **O LocDev pergunta quando um servidor aparece**: quando um contêiner ou um
  servidor em uma pasta de projeto começa a responder, o app abre e oferece um
  endereço, uma vez por servidor. Para desligar, use Ferramentas → Portas
  locais ou `locdev forward ask off`.
- **Prepare este computador**: o primeiro `locdev start` e o Dashboard mostram o
  que falta configurar (`.test`, HTTPS, portas 80 e 443), e o
  `locdev doctor --fix` faz isso com você, perguntando antes de cada alteração.
- **Vindo de outra ferramenta**: o LocDev encontra os sites do Laragon, Herd,
  Valet, XAMPP, WampServer e MAMP e os serve onde estão, sem mexer nos
  arquivos.

### Alterado

- O Doctor diz qual programa ocupa a porta 80 ou 443, verifica todas as pastas
  do LocDev e se ele pode ler cada projeto, e no app tem um botão ao lado do
  que consegue resolver.

### Corrigido

- Depois de instalar uma versão nova por cima, o daemon antigo continuava
  rodando e as novidades falhavam com uma mensagem longa de "unknown request".
  Agora o app avisa em qualquer tela, com um botão que o reinicia.
- O Doctor avisava que faltava PHP, Composer, Node.js ou npm mesmo quando o
  LocDev já o tinha instalado.
- A interface de terminal perdia as barras invertidas de um caminho do Windows
  entre aspas.

## [0.21.0] - 2026-12-25

App 0.21.0 com daemon e CLI 0.20.0.

### Adicionado

- **Abrir no celular**: o site ganha um endereço na sua rede local, com QR
  code, para os aparelhos do mesmo Wi-Fi. Os assets e o hot reload do Vite
  também funcionam ali, inclusive ao lado do Laravel. No menu do site, na
  barra de endereço, em Ferramentas → Túneis e em `locdev lan start|stop|list`.
- A Visão geral de um site oferece instalar as versões que ele pede e que não
  estão neste computador: Node.js, PHP, npm, pnpm, Yarn, Bun e Composer. No
  terminal, `locdev runtime install --site <site>`.
- O LocDev baixa o Bun e o npm, em qualquer versão publicada, verificados como
  os outros. Ferramentas → Instaladores instala o Bun do mesmo jeito.
- A Visão geral de um site mostra o README do projeto.
- `.bun-version` e os lockfiles (`pnpm-lock.yaml`, `yarn.lock`, `bun.lock`)
  dizem de qual gerenciador de pacotes o site precisa.

### Alterado

- A splash não segura mais um tempo fixo, e a animação dela não ocupa mais o
  processador. O daemon busca os runtimes em paralelo e lembra o resultado.
- As notificações ficam agrupadas por site e, dentro dele, por tipo, com
  filtros e ações por site. Listas longas carregam por partes, então rolar a
  tela não trava.
- Os diálogos escurecem a janela em vez de desfocá-la, o que era lento sem uma
  boa placa de vídeo.

### Corrigido

- No Windows, o LocDev podia ficar vários segundos sem responder, logo depois
  de iniciar e a cada dois minutos: ele segurava todo o resto enquanto
  consultava o PowerShell sobre os endereços `.test`.
- Parar o LocDev com uma criação de projeto aberta num terminal deixava o
  daemon e aquele programa rodando em segundo plano.
- O app ficava na splash até o limite de 8 segundos em sistemas que não
  desenham uma janela escondida: a janela principal esperava o próprio primeiro
  quadro.
- O Vite e o Angular (SSR) recusavam o endereço `.test` do site ("Blocked
  request", erro 400) se a configuração do projeto não o liberasse.
- O Nuxt respondia 403 durante o primeiro build, em vez da página de
  carregamento dele.
- Novo projeto: o Symfony parava numa pergunta sobre Docker, e o Nuxt com pnpm
  na aprovação dos scripts de build.
- Os downloads falhavam atrás de um antivírus ou proxy de empresa que
  inspeciona HTTPS: o LocDev agora confia nos certificados em que o sistema
  confia.
- Os links da documentação do Solid e do SolidStart, que mudaram com o Solid 2.
  Projetos novos com Solid 2 são reconhecidos e executados.

## [0.20.0] - 2026-12-25

App 0.20.0 com daemon e CLI 0.19.0.

### Alterado

- Ferramentas → Instaladores usa o instalador do próprio projeto. No Windows:
  o script do uv, o `rustup-init.exe` (Rust e Cargo não tinham comando ali), o
  Python pelo gerenciador de instalação do python.org, o instalador do Git for
  Windows, o binário da release do Symfony CLI, e o pipx pelo pip. No macOS: o
  pacote do python.org, as Command Line Tools da Apple para o Git e o script
  do Symfony. Os downloads do Rust, do Symfony e do Git for Windows são
  conferidos com o hash que o projeto publica. winget, Scoop e Homebrew não
  são mais necessários para eles (o Homebrew ainda é para o pipx).
- Windows: o app põe a própria pasta no `Path` do usuário na primeira vez que
  abre, e o `locdev` funciona em qualquer terminal novo, inclusive no Git Bash.
  Configurações → Sobre remove, e continua removido.

### Corrigido

- Windows: a CLI e o daemon não iniciavam sem o runtime do Visual C++
  (`VCRUNTIME140.dll não foi encontrado`); agora ele vem embutido neles.
- Windows: o comando `locdev` falhava quando a pasta do usuário tem acento no
  nome, e mudar o `Path` expandia entradas como `%USERPROFILE%\bin`. Ele não
  passa mais por um `locdev.cmd`.
- Windows: as cores aparecem como cores, e não como códigos do tipo `←[32m`,
  no console clássico.
- Windows: instalar por cima de um LocDev em execução, pelo instalador do app
  ou pelo `install.ps1`, para o daemon antes em vez de falhar no arquivo em
  uso. Desinstalar também tira a pasta do `Path`.
- Windows: o `python` vazio que abre a Microsoft Store não conta mais como
  Python instalado.
- O app travava e usava o processador parado: cada tela era redesenhada a cada
  poucos segundos mesmo sem novidade, e as luzes de status animavam uma sombra
  a cada quadro. Com o painel parado, esse trabalho ficou cerca de 10 vezes
  menor.
- As Configurações não congelam mais a janela enquanto leem ou mudam o início
  com o sistema.

## [0.19.2] - 2026-11-25

App 0.19.2 com daemon e CLI 0.18.2.

### Adicionado

- Os instaladores ganharam arte própria, feita a partir do logo: um ícone de
  instalador com um selo de download e as imagens de boas-vindas e das
  páginas no Windows (NSIS e MSI), e uma janela com uma seta para Aplicativos
  no `.dmg` do macOS.
- Cópias instaladas pelo `.deb` ou `.rpm` se atualizam sozinhas: o app
  instala o pacote da release com a ferramenta de pacotes do sistema, que
  pede sua senha (`pkexec`). Uma cópia instalada antes disso precisa de uma
  atualização manual.
- Ferramentas → Instaladores: comandos de instalação para Python, pipx e Git
  no Windows e no macOS.
- Projetos novos criados pelo app vão por padrão para `~/LocDev/Sites`
  (criada no primeiro uso).
- Remover um site pode também mover a pasta para a lixeira (uma opção no
  diálogo, `locdev remove <nome> --delete-files`); recusado para uma pasta
  que contém outros sites, a pasta pessoal ou a raiz de um disco.
- Um site cuja pasta é apagada fora do LocDev é parado e removido em
  segundos, com uma notificação (não um num disco ou compartilhamento
  desconectado).

### Alterado

- Novo projeto: escolher um framework abre o formulário numa tela própria;
  ao terminar, o site inicia sozinho e o botão dele mostra Rodando.
- Os instaladores rodam sem as opções que pulam as perguntas deles
  (`--no-interaction` no `laravel new`, no Composer e no `artisan migrate`,
  `--yes` no `create-next-app` e no `create-astro`, `--defaults` no
  `ng new`): o que as escolhas do LocDev não respondem, o instalador
  pergunta no terminal, onde aparecem a saída e os erros.
- O Bun é instalado pelo script dele (em `~/.bun/bin`) em vez de
  `npm install -g`, que exige administrador com um Node.js do sistema. O
  Rails é instalado por usuário quando a pasta de gems do Ruby não aceita
  escrita.

### Corrigido

- Next.js com rewrites do middleware, como o prefixo de idioma do next-intl:
  500 em HTTPS (`Failed to proxy … EPROTO … wrong version number`) ou um
  loop de redirecionamentos (`ERR_TOO_MANY_REDIRECTS`) com o idioma padrão
  sem prefixo. O servidor de desenvolvimento agora inicia com
  `--hostname localhost` (mantido em 127.0.0.1 por
  `NODE_OPTIONS=--dns-result-order=ipv4first`), então o Next não faz mais
  proxy desses rewrites para si mesmo. Os sites salvos com o comando antigo
  passam para o novo quando o daemon inicia.
- Clicar numa notificação do sistema (Linux) abre o app no assunto dela,
  como um clique na lista de notificações: a aba do site, a mensagem no
  Mailbox, a atualização; um resumo de várias abre a lista.
- Switches: clicar no texto de um switch podia alternar outro ou nenhum em
  alguns motores web; agora o texto alterna o próprio switch. Os selects do
  Novo projeto mostravam a opção escolhida em inglês.
- O pnpm 11 e posteriores não iniciavam (`SyntaxError: Invalid or
  unexpected token`): o LocDev rodava pelo Node.js o arquivo provisório que
  vem no pacote. Agora ele instala o binário nativo do pnpm, conferido no
  registro como o pacote, e reinstala as cópias quebradas quando o daemon
  inicia.
- O aviso de atualização mostrava "Invalid Date" ao lado da versão.
- Ao adicionar um site, clicar em "Iniciar com o LocDev" alternava
  "Iniciar agora" (e clicar num arquivo de um commit marcava o primeiro).
- Novo projeto: escolher um framework rola até os campos dele.
- Ferramentas → Instaladores: o Symfony CLI aparecia como não instalado
  depois do instalador (ele foi para `~/.config/symfony-cli/bin`);
  ferramentas das pastas dos instaladores passavam na frente dos runtimes
  do LocDev; a lista agora verifica de novo quando uma instalação termina.
- Textos que apareciam só em inglês: frameworks, opções e ferramentas em
  Novo projeto e Instaladores, os passos do plano, o aviso do cofre de
  segredos, a página da CLI e rótulos em todo o site.
- Sites PHP abertos em HTTPS (Laravel, Symfony, WordPress, Bedrock, PHP
  puro) apontavam os próprios assets, fontes e a toolbar do Symfony com
  `http://`, e o navegador os bloqueava como _mixed content_. Todo site PHP
  agora carrega o `auto_prepend_file` do LocDev, que dá às requisições que
  chegaram ao proxy por HTTPS as variáveis de servidor que um servidor TLS
  define (`HTTPS`, `REQUEST_SCHEME`, `SERVER_PORT`). Nenhum arquivo do
  projeto muda.
- Numa requisição HTTPS, um redirecionamento para `http://` no mesmo host
  passa a apontar para `https://`, então apps com URL configurada em
  `http://` (o `WP_HOME` do Bedrock) não levam mais o navegador de volta ao
  HTTP.
- Laravel com o auxiliar Vite: no Vite 8.3 ou mais novo, a página carregava
  os assets de `https://127.0.0.1:<porta>`, que o certificado do Vite não
  cobria. O certificado agora inclui `localhost`, `127.0.0.1` e `::1`.
- Nuxt 4.1 ou mais novo: o selo de erros do modo dev (`/__nuxt_dev__/…`)
  respondia 403 em `<site>.test`.
- Django: projetos novos respondiam 400 (`DisallowedHost`) em
  `<site>.test`. O LocDev agora acrescenta `.test` ao `ALLOWED_HOSTS` e o
  protocolo do proxy (`SECURE_PROXY_SSL_HEADER`) às configurações dos
  projetos novos, dentro de `if DEBUG:`; a nota para projetos existentes
  diz o que acrescentar.
- ASP.NET Core: os assets estáticos respondiam 500, porque o `dotnet run
  --no-launch-profile` rodava em Production. O LocDev define
  `ASPNETCORE_ENVIRONMENT=Development`, a menos que o site defina.
- NestJS: a criação do projeto parava nas perguntas novas do Nest CLI
  (`@nestjs/observe`, skills de agentes).
- Bedrock: era detectado como PHP genérico e servido da raiz do projeto em
  vez de `web/`. Agora é um site WordPress servido de `web/`, e projetos
  novos recebem um `.env` com o `WP_HOME` do site.

## [0.19.1] - 2026-11-24

App 0.19.1 com daemon e CLI 0.18.1.

### Alterado

- As URLs dos sites sempre usam `.test`. Enquanto `*.test` ainda não
  resolve, `<site>.localhost` continua funcionando como alternativa.

### Corrigido

- Windows: quando outro programa (como o Acrylic DNS Proxy) ocupa a porta 53,
  o servidor DNS agora informa qual é, em vez de dizer que precisa de
  privilégios elevados, e o Doctor sugere liberar a porta.
- Windows: recusar o pedido de administrador é informado como cancelado, e
  não mais como uma alteração bem-sucedida.

## [0.19.0] - 2026-11-24

Versão inicial. App 0.19.0 com daemon e CLI 0.18.0, para Linux (x86_64 e ARM64), macOS (Apple Silicon e Intel) e Windows, com código aberto sob a licença Apache 2.0.

### Adicionado

#### Base

- Um daemon (`locdevd`) concentra as operações; a CLI (`locdev`) e o app desktop (Tauri) usam o mesmo protocolo. As operações do app têm comandos na CLI, e `locdev` sem argumentos abre uma interface de terminal em tela cheia (`ctrl+p` acessa páginas, sites e comandos).
- Execução nativa, sem exigir Docker ou WSL. Proxy reverso HTTP, HTTPS e WebSockets, DNS para `*.test` (systemd-resolved, `/etc/resolver`, NRPT no Windows) e CA local com restrições de nomes, certificados por site e subdomínios profundos. `locdev doctor` verifica a configuração, e o LocDev pode iniciar no login.
- Alterações do sistema mostram um plano e pedem confirmação. Tudo o que o LocDev grava no sistema recebe uma marca; a desinstalação remove somente o que foi marcado.

#### Sites

- Detecção por 46 definições de frameworks: Laravel, WordPress, Symfony, Next.js, Nuxt, Astro, SvelteKit, Vite, NestJS, Django, Flask, FastAPI, Rails, Go, Rust, .NET e outros. As definições são assinadas e podem ser atualizadas sem uma nova versão do app.
- Servidores de desenvolvimento supervisionados, com logs, reinício com espera progressiva, CPU e memória. O Vite auxiliar do Laravel só inicia após sua decisão; processos como filas, Horizon, scheduler e Reverb são oferecidos por framework.
- Sites estáticos (`index.html`) no servidor do LocDev: somente loopback, URLs limpas, `404.html`, sem exigir Python ou Node.
- Diretórios monitorados: projetos dentro de uma pasta monitorada viram sites, acompanhando a criação e remoção das pastas.
- Subdomínios por site, com regras para encaminhar a outra porta ou processo (`locdev subdomain`, `locdev route`).
- Abas de sites com barra de endereço, menu compartilhado entre o botão ⋯ e o clique direito, e editor de código preferido: VS Code, Cursor, Windsurf, VSCodium, Zed, Sublime Text e JetBrains.
- Métricas por site (aba Métricas, `locdev metrics`): classes de status, latências p50/p95/p99, requisições por minuto, caminhos mais acessados e requisições recentes, contadas pelo proxy e mantidas somente em memória.
- Laravel Tinker (aba Tinker, `locdev tinker`): execução de código ou console interativo com o PHP e o ambiente do site.

#### Runtimes

- Versões de Node.js e PHP por site (fixada, padrão ou do sistema), além de npm, pnpm, Yarn, Bun e Composer. Downloads são instalados após conferir o checksum publicado pela fonte: Node.js do nodejs.org e PHP do StaticPHP (Linux/macOS) e windows.php.net (Windows).
- Detecção de versões já instaladas por apt, Homebrew, nvm, fnm e PATH, sem remover versões do sistema. As versões padrão também podem ser usadas no terminal (`locdev runtime terminal on`).
- Configuração do PHP por versão: memória, uploads, limites de tempo, OPcache e outras opções. Cada mudança tem revisão por diff, backup, validação pelo PHP e reversão se o PHP a rejeitar.
- Extensões do PHP: módulos carregados por cada PHP, arquivos da pasta de extensões ainda não carregados e, por site, extensões obrigatórias e recomendadas pelos pacotes (`locdev runtime modules`, `locdev runtime extensions`).

#### Novos projetos e ferramentas

- Novos projetos pelos instaladores oficiais quando disponíveis, com prévia do comando e execução em um terminal no app: Laravel, Symfony, Bedrock, WordPress, Next.js, Vite, Vue, Angular, Nuxt, Astro, SvelteKit, NestJS, Django, Flask, FastAPI, Rust (Axum e Actix Web), Rails e ASP.NET Core. Opcionalmente, cria um banco e cadastra a pasta como site. Stacks sem gerador adequado recebem arquivos iniciais mínimos.
- Laravel faz as perguntas de `laravel new`, na mesma ordem: starter kit, stack, provedor de autenticação, componentes Livewire em arquivo único e equipes.
- Instaladores no app: PHP, Composer, Node.js e pnpm como runtimes verificados; instalador Laravel, Symfony CLI, Bun, uv, Poetry, rustup, WP-CLI, Git e SDK .NET com o comando documentado pelo publicador para o sistema.

#### Serviços e dados

- Instâncias gerenciadas de PostgreSQL, MariaDB, MySQL, MongoDB, Redis e Valkey, cada uma com dados, porta, logs e backups próprios. Downloads diretos usam o SHA-256 publicado pela fonte. Outras instalações, como MySQL 8.0/8.4, Redis e mais versões de PostgreSQL/MongoDB, podem usar Homebrew, apt ou winget pelo app.
- Database Manager (`locdev db`): tabelas, linhas, SQL com verificações de comandos destrutivos e navegador de chaves Redis/Valkey. As credenciais ficam no daemon.
- Variáveis de ambiente e secrets compartilhados, injetados nos processos sem editar o `.env`, com cofre cifrado.
- Mailbox: servidor SMTP somente de captura em loopback, com integração por framework.
- Email Studio: edição visual de templates, Mailables e componentes, preservando o Blade fora dos blocos gerenciados byte a byte, com prévias e histórico.
- Config Files: formulários para opções conhecidas dos arquivos de configuração do projeto, edição de JSON e JS/TS sem executar código do projeto, histórico e análise.

#### Código, CI e deploy

- Git no app: alterações, commits, branches, worktrees (cada branch como site próprio), stashes e remotos. Operações destrutivas mostram as perdas, exigem frase de confirmação e senha opcional e fazem backup antes.
- GitHub: conta no keyring do sistema, issues, pull requests e execuções de workflows.
- Editor de GitHub Actions: templates por stack, edição visual e YAML. Verificações de segurança e boas práticas com sugestões de correção. Instalação de actionlint pelo app e versões locais de cada workflow.
- Dependências: atualizações, compatibilidade e vulnerabilidades pelo OSV, com planos de atualização confirmados pelo usuário.
- Assistente de deploy: plataformas ordenadas por compatibilidade, checagens de preparo e geração de `render.yaml`/`netlify.toml`; deploy, rollback e logs da Vercel/Netlify pelas APIs públicas.
- Túneis: compartilhamento de sites em execução com Cloudflare Quick Tunnel, com proteção opcional por e-mail.

#### Depuração e app

- Debug Center: exceções, logs de erro, respostas HTTP 5xx, falhas de processos e `dump()`/`dd()` do PHP, agrupados por problema com causas prováveis. Secrets reconhecíveis são ocultados antes de armazenar os eventos.
- Tarefas em segundo plano e notificações no app, no sistema e no ícone da bandeja, com modo offline e configuração por automação.
- App em português brasileiro, inglês, espanhol e japonês, temas claro/escuro, barra de título e barras de rolagem próprias, atalhos editáveis e verificações de acessibilidade WCAG 2.2 AA nas telas.
- Atualizações consultadas nas releases do GitHub e instaladas por escolha do usuário, com verificação da chave de assinatura do LocDev. CLI avulsa com `install.sh`/`install.ps1` e conferência de `SHA256SUMS`.
- Site de documentação em quatro idiomas, com tutoriais, referência da CLI gerada do código e comparação com outras ferramentas conferida contra o repositório.
