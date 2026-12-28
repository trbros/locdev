# Instalação

## Instaladores

Cada versão traz instaladores para as três plataformas e um arquivo `SHA256SUMS` para conferir os downloads. A página [Download](/download) do site já abre no seu sistema, com os arquivos da versão mais recente; o [Changelog](/changelog) mostra o que existe em cada versão. Para compilar você mesmo, veja o código-fonte abaixo.

| Plataforma | Arquivos                                    | Observações                                                      |
| ---------- | ------------------------------------------- | ---------------------------------------------------------------- |
| Linux      | `.deb`, `.rpm`, `.AppImage` (x86_64, ARM64) | O `.deb` e o `.rpm` instalam `locdev` e `locdevd` em `/usr/bin`. |
| macOS      | `.dmg` (Apple Silicon e Intel)              | Requer macOS 11 ou mais recente.                                 |
| Windows    | `.msi` e instalador NSIS                    | O NSIS instala por usuário, sem precisar de administrador.       |

O app inclui o daemon e a CLI: eles são instalados ao lado do executável, e o app inicia o daemon sozinho na primeira abertura.

> [!WARNING]
> Enquanto os binários não forem assinados, o macOS (Gatekeeper) e o Windows (SmartScreen) mostram um aviso na primeira execução. Confira o hash com `SHA256SUMS` antes de prosseguir.

```bash
# conferir um download
sha256sum -c SHA256SUMS --ignore-missing
```

Para remover o LocDev, veja o comando de cada sistema em [Desinstalar](/docs/uninstalling).

### CLI avulsa

Para usar só pelo terminal, cada versão traz `locdev-<versão>-<alvo>.tar.gz` (Linux x86_64 e ARM64, macOS Apple Silicon e Intel) e `.zip` (Windows), com `locdev` e `locdevd`, sem o app. Os scripts de instalação baixam o arquivo da sua plataforma, conferem o SHA-256 contra o `SHA256SUMS` da versão e copiam os dois programas para uma pasta sua, sem administrador:

```bash
# Linux e macOS: instala em ~/.local/bin (LOCDEV_INSTALL_DIR muda a pasta)
curl -fsSL https://github.com/trbros/locdev/releases/latest/download/install.sh | sh
```

```powershell
# Windows: instala em %LOCALAPPDATA%\LocDev\cli e põe a pasta no Path do usuário
irm https://github.com/trbros/locdev/releases/latest/download/install.ps1 | iex
```

`LOCDEV_VERSION=v0.8.0` fixa uma versão. Sem os scripts, descompacte o arquivo e coloque `locdev` e `locdevd` juntos em uma pasta do seu `PATH`.

### A CLI que vem com o app

O app traz a mesma CLI. O `.deb` e o `.rpm` já a põem em `/usr/bin`; nos demais formatos, **Configurações → Sobre → linha de comando** mostra a versão da CLI incluída e o botão **Adicionar o locdev ao terminal**, que cria um pequeno script por usuário (`~/.local/bin/locdev`). No Windows, o app põe a própria pasta no `Path` do usuário na primeira vez que abre, e o `locdev` funciona em qualquer terminal novo. O mesmo botão desfaz isso, e o app não adiciona de novo; um `locdev` que não seja do LocDev nunca é substituído.

## Dependências opcionais

- **Linux, Chrome e Firefox:** para que esses navegadores confiem na CA local, instale o `certutil` (pacote `libnss3-tools` no Debian/Ubuntu, `nss-tools` no Fedora).
- **Runtimes:** o LocDev usa o PHP, o Node e os gerenciadores de pacotes que já estão na máquina e também instala versões verificadas por site ([Runtimes](/docs/runtimes)). O `doctor` mostra o que encontrou.

## A partir do código-fonte

Para compilar o código, instale Git, Rust estável ([rustup](https://rustup.rs)), Node.js 22.18+, pnpm (`npm install -g pnpm`; ele troca sozinho para a versão indicada em cada `package.json`) e as ferramentas de compilação do seu sistema:

```bash
# Linux (Debian, Ubuntu)
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev

# macOS
xcode-select --install

# Windows: instale a carga de trabalho "Desenvolvimento para desktop com C++"
# https://visualstudio.microsoft.com/visual-cpp-build-tools/
```

Para abrir o app a partir do código: se o LocDev estiver instalado, encerre-o antes pelo ícone na bandeja (fechar a janela não basta) e execute `locdev stop`, porque os dois usam as mesmas portas e os mesmos dados.

```bash
git clone https://github.com/trbros/locdev.git
cd locdev/apps/desktop
pnpm install
pnpm tauri dev                     # a primeira vez leva vários minutos
pnpm tauri build                   # instaladores para o seu sistema, em target/release/bundle
```

`pnpm tauri dev` compila o daemon e a CLI, depois o app, e abre a janela. Deixe o terminal aberto; `Ctrl+C` fecha o app. O daemon continua servindo seus sites: `./target/debug/locdev stop`, na raiz do repositório, o encerra. No Windows, encerre-o antes de compilar de novo, porque um programa em execução não pode ser substituído.

O [README](https://github.com/trbros/locdev/blob/main/README.pt-BR.md#development) traz os pacotes para Fedora e Arch e os outros comandos.
