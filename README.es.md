<p align="center"><img src="logo.png" width="112" alt="LocDev" /></p>

# LocDev

[English](README.md) · [Português (Brasil)](README.pt-BR.md) · [Español](README.es.md) · [日本語](README.ja.md)

Tus proyectos, runtimes y herramientas de desarrollo en un solo lugar. LocDev es un entorno de desarrollo gratuito y de código abierto para **Linux, macOS y Windows**, con aplicación de escritorio, CLI e interfaz de terminal sobre el mismo daemon en Rust. Ejecuta PHP, Node.js y otras stacks de forma nativa, sin exigir Docker ni WSL.

**[Documentación](https://locdev.app/es/docs) · [Descargar](https://locdev.app/es/download) · [Historial de cambios](CHANGELOG.es.md) · [Apoya el proyecto](https://locdev.app/es/donate)**

![LocDev](apps/docs/public/screenshots/es/dark/dashboard.webp)

<a id="contents"></a>

## Índice

- [Instalación](#install)
- [Primeros pasos](#quick-start)
- [Qué incluye](#features)
- [Documentación completa](#documentation)
- [Referencia de la CLI](#cli)
- [Dominios y HTTPS](#network)
- [Arquitectura y desarrollo](#development)
- [Privacidad, seguridad y limitaciones](#security)
- [Contribuye y apoya](#community)
- [Desarrolladora y licencia](#credits)

<a id="install"></a>

## Instalación

Descarga el instalador de tu sistema en la [página de descargas](https://locdev.app/es/download) o en [GitHub Releases](https://github.com/trbros/locdev/releases/latest). La distribución de escritorio incluye `locdevd` y `locdev`. Los formatos dependen de la versión: `.dmg`, `.msi`/NSIS `.exe`, `.AppImage`, `.deb` y `.rpm`. Comprueba los archivos publicados para tu arquitectura.

Para instalar solo la CLI, el instalador verifica el archivo con el `SHA256SUMS` de la versión:

```sh
curl -fsSL https://github.com/trbros/locdev/releases/latest/download/install.sh | sh
```

```powershell
irm https://github.com/trbros/locdev/releases/latest/download/install.ps1 | iex
```

Estas direcciones requieren una versión publicada. La firma de código del sistema operativo y el actualizador firmado de la aplicación son mecanismos distintos; consulta las notas de la versión. Puedes usar runtimes ya instalados o instalar otras versiones desde LocDev.

<a id="quick-start"></a>

## Primeros pasos

Registra un proyecto existente e inicia su servidor de desarrollo. Sustituye la ruta del ejemplo por la carpeta de tu proyecto:

```sh
locdev start
locdev add /path/to/blog --name blog
locdev up blog
locdev domain blog
locdev logs blog -f
locdev doctor
```

Abre la URL que muestra `locdev domain blog`. La aplicación de escritorio ofrece las mismas operaciones; ejecuta `locdev` sin argumentos para abrir la interfaz de terminal. El framework se detecta y se sugiere un comando de desarrollo; también se admiten comandos personalizados. Detener o quitar un sitio del registro no elimina los archivos del proyecto.

<a id="features"></a>

## Qué incluye

| Área | Funciones |
| --- | --- |
| [Sitios y frameworks](https://locdev.app/es/docs/sites) | Detección de frameworks, registro de proyectos, carpetas supervisadas, pestañas de sitios, dominios, subdominios, comandos personalizados, logs y editor preferido. LocDev sirve directamente los sitios HTML estáticos. Un contenedor de Docker o cualquier otro servidor que ya corre en un puerto también puede tener una dirección `.test`. |
| [Runtimes y PHP](https://locdev.app/es/docs/runtimes) | Node.js y PHP por sitio; detección de versiones instaladas, valores predeterminados, versiones fijadas por proyecto y scripts de terminal. Integraciones con npm, pnpm, Yarn, Bun y Composer. Configuración de PHP con diff, copia de seguridad y validación; diagnóstico de extensiones obligatorias y recomendadas. |
| [Proyectos nuevos e instaladores](https://locdev.app/es/docs/new-project) | Instaladores oficiales cuando están disponibles, con vista previa del comando y terminal interactivo. Opciones de starter kit de Laravel, selección de runtime, base de datos opcional y registro del sitio. Archivos iniciales mínimos para stacks sin generador adecuado. |
| [Servicios y bases de datos](https://locdev.app/es/docs/services) | Instancias de PostgreSQL, MariaDB/MySQL, MongoDB, Redis y Valkey con datos, puertos, logs y copias en frío separados. Descargas verificadas cuando la fuente publica checksums; integración con gestores de paquetes del sistema para otras instalaciones. |
| [Database Manager](https://locdev.app/es/docs/database) | Tablas, filas, consultas y edición SQL, con confirmación de sentencias destructivas; explorador de claves Redis/Valkey. El daemon resuelve las credenciales. Se admiten instancias de MongoDB, pero no se incluye un explorador de datos MongoDB. |
| [Entorno y secretos](https://locdev.app/es/docs/environment) | Variables y perfiles compartidos, secretos cifrados e inyección solo en el proceso que conserva los valores del `.env` del proyecto. Sincronización revisada, copias de seguridad e historial al escribir archivos de entorno. |
| [Mailbox y Email Studio](https://locdev.app/es/docs/email-studio) | SMTP local solo de captura, bandejas por sitio, adjuntos e integración por framework. Bloques visuales de correo, Mailables, componentes y vistas previas estáticas o del framework, conservando Blade fuera de los bloques gestionados. |
| [Almacenamiento de archivos](https://locdev.app/es/docs/storage) | Un servidor compatible con S3 en tu equipo, con subidas y enlaces firmados de verdad, una pantalla para ver los archivos y código de subida para tu framework. Cuentas opcionales de Amazon S3, Cloudflare R2, Spaces, B2, Wasabi y Supabase, con las claves secretas cifradas. |
| [Webhooks](https://locdev.app/es/docs/webhooks) | Mira los webhooks que recibe cada sitio, comprueba las firmas, reenvíalos o envía un ejemplo firmado, para Stripe, GitHub, Mercado Pago, Shopify, Paddle, Slack y Standard Webhooks. |
| [LocDev en el móvil](https://locdev.app/es/docs/mobile) | Mira, inicia y detén proyectos desde la app para Android, muy pronto en Google Play, en la red local. Varios equipos a la vez. Con acceso completo: un editor que también funciona con los demás editores del móvil, terminal, bases de datos, actualización de paquetes y Git. |
| [Archivo del proyecto e inicio de sesión social](https://locdev.app/es/docs/project-file) | `locdev.toml` y `locdev setup` llevan del clon al sitio en marcha. «Iniciar sesión con Google» funciona en `.test`, y un proveedor de prueba no necesita cuenta. |
| [Agentes de IA](https://locdev.app/es/docs/mcp) | `locdev mcp` da a Claude Code, Cursor, Codex y VS Code tus sitios, errores, correos, webhooks y datos de solo lectura. |
| [Archivos de configuración](https://locdev.app/es/docs/config-files) | Formularios para opciones reconocidas, edición de código, análisis, diffs, copias de seguridad e historial. JSON y JS/TS se analizan sin ejecutar el código de configuración del proyecto; los valores calculados pueden ser de solo lectura. |
| [Git y GitHub](https://locdev.app/es/docs/git) | Cambios, commits, ramas, stashes, remotos y worktrees que pueden convertirse en sitios. Las operaciones destructivas incluyen vista previa, confirmación y copias de seguridad. Cuenta de GitHub, issues, pull requests y ejecuciones de workflows. |
| [GitHub Actions](https://locdev.app/es/docs/actions) | Plantillas por stack, edición visual y YAML, validación de seguridad, sugerencias de corrección, instalación opcional de actionlint e historial local de workflows. |
| [Dependencias](https://locdev.app/es/docs/dependencies) | Listado de dependencias, actualizaciones, compatibilidad y vulnerabilidades mediante OSV, con planes de actualización revisados antes de ejecutarlos. Búsqueda e instalación desde los registros oficiales, con lo que cada uno puede verificar. |
| [Deploy y uso compartido](https://locdev.app/es/docs/deploy) | Compatibilidad con plataformas, comprobaciones de preparación, generación de configuración y operaciones en las API de Vercel/Netlify conectadas. Comparte un sitio activo con Cloudflare Quick Tunnel, teniendo en cuenta el acceso público y los límites del proveedor. |
| [Debug Center](https://locdev.app/es/docs/debug-center) | Fallos de procesos, excepciones, logs de error, respuestas 5xx del proxy y dumps PHP, agrupados por problema con causas probables. Los secretos reconocibles se ocultan antes de almacenarlos; la retención es configurable. |
| [Métricas y Tinker](https://locdev.app/es/docs/metrics) | Conteo de peticiones del proxy, clases de estado, percentiles de latencia, rutas más visitadas y peticiones recientes, solo en memoria. Fragmentos y consola interactiva de Laravel Tinker con el PHP y entorno del sitio. |
| [Experiencia de escritorio](https://locdev.app/es/docs/app) | Inglés, portugués de Brasil, español y japonés; temas claro/oscuro, atajos configurables, paleta de comandos, bandeja, tareas en segundo plano, notificaciones, actualizaciones y comprobaciones de accesibilidad. |
| [Diagnóstico y automatización](https://locdev.app/es/docs/doctor) | Doctor comprueba puertos, permisos, el dominio `.test`, HTTPS y runtimes; `locdev doctor --fix` resuelve lo que puede y trae los sitios de Laragon, Herd, Valet o XAMPP. Inicio de sesión opcional, modo sin conexión, cancelación y reintento de tareas y ajustes por automatización. |

### Las pantallas más nuevas

| Almacenamiento de archivos | Webhooks |
| --- | --- |
| ![Almacenamiento de archivos](apps/docs/public/screenshots/es/dark/storage.webp) | ![Webhooks](apps/docs/public/screenshots/es/dark/webhooks.webp) |
| **LocDev en tu teléfono** | **Buscar e instalar paquetes** |
| ![LocDev en tu teléfono](apps/docs/public/screenshots/es/dark/phone-pair.webp) | ![Buscar e instalar paquetes](apps/docs/public/screenshots/es/dark/package-search.webp) |
| **Subdominios para cualquier framework** | **Primeros pasos** |
| ![Subdominios para cualquier framework](apps/docs/public/screenshots/es/dark/subdomain-files.webp) | ![Primeros pasos](apps/docs/public/screenshots/es/dark/first-steps.webp) |

<a id="documentation"></a>

## Documentación completa

El manual completo está en **[locdev.app/docs](https://locdev.app/docs)**. Los enlaces siguientes abren las guías en español de instalación, flujos de trabajo, configuración, mantenimiento y referencia. Los artículos fuente están en [`apps/docs/content/docs`](apps/docs/content/docs).

- [Qué es LocDev](https://locdev.app/es/docs/introduction)
- [Instalación](https://locdev.app/es/docs/installation)
- [Inicio rápido](https://locdev.app/es/docs/getting-started)
- [Recorrido por la aplicación](https://locdev.app/es/docs/app)
- [Atajos de teclado](https://locdev.app/es/docs/shortcuts)
- [Tutorial: un sitio Laravel desde cero](https://locdev.app/es/docs/tutorial-laravel)
- [Tutorial: un proyecto Node.js que ya tienes](https://locdev.app/es/docs/tutorial-node)
- [Tutorial: versiones de PHP y Node.js por proyecto y en la terminal](https://locdev.app/es/docs/tutorial-versions)
- [Sitios y procesos](https://locdev.app/es/docs/sites)
- [Carpetas monitoreadas](https://locdev.app/es/docs/parked-folders)
- [Dominios .test (DNS)](https://locdev.app/es/docs/domains)
- [Subdominios y comodines](https://locdev.app/es/docs/subdomains)
- [HTTPS y CA local](https://locdev.app/es/docs/https)
- [Runtimes y gestores de paquetes](https://locdev.app/es/docs/runtimes)
- [Configuración de PHP](https://locdev.app/es/docs/php-settings)
- [Frameworks y stacks](https://locdev.app/es/docs/frameworks)
- [Servidores de desarrollo](https://locdev.app/es/docs/servers)
- [Nuevo proyecto](https://locdev.app/es/docs/new-project)
- [Archivo del proyecto (locdev.toml)](https://locdev.app/es/docs/project-file)
- [Editor de código](https://locdev.app/es/docs/editors)
- [Agentes de IA (MCP)](https://locdev.app/es/docs/mcp)
- [Debug Center](https://locdev.app/es/docs/debug-center)
- [Métricas de solicitudes](https://locdev.app/es/docs/metrics)
- [Tinker](https://locdev.app/es/docs/tinker)
- [Variables de entorno y secrets](https://locdev.app/es/docs/environment)
- [Servicios: bases de datos y cachés](https://locdev.app/es/docs/services)
- [Database Manager](https://locdev.app/es/docs/database)
- [Mailbox](https://locdev.app/es/docs/mailbox)
- [Webhooks](https://locdev.app/es/docs/webhooks)
- [Almacenamiento de archivos](https://locdev.app/es/docs/storage)
- [Inicio de sesión social](https://locdev.app/es/docs/social-login)
- [Email Studio](https://locdev.app/es/docs/email-studio)
- [Config Files](https://locdev.app/es/docs/config-files)
- [Asistente de deploy](https://locdev.app/es/docs/deploy)
- [Túneles](https://locdev.app/es/docs/tunnels)
- [LocDev en el móvil](https://locdev.app/es/docs/mobile)
- [Dependencias, jobs y notificaciones](https://locdev.app/es/docs/dependencies)
- [Git, GitHub y protección](https://locdev.app/es/docs/git)
- [GitHub Actions builder](https://locdev.app/es/docs/actions)
- [Solución de problemas](https://locdev.app/es/docs/doctor)
- [Solución de problemas](https://locdev.app/es/docs/troubleshooting)
- [Actualizar LocDev](https://locdev.app/es/docs/updating)
- [Desinstalar LocDev](https://locdev.app/es/docs/uninstalling)
- [CLI](https://locdev.app/es/docs/cli)
- [Configuración](https://locdev.app/es/docs/configuration)
- [Arquitectura](https://locdev.app/es/docs/architecture)
- [Seguridad](https://locdev.app/es/docs/security)
- [Iniciar con el sistema](https://locdev.app/es/docs/service)

<a id="cli"></a>

## Referencia de la CLI

Usa `locdev --help` y `locdev <comando> --help` para consultar los argumentos exactos. La [referencia completa de la CLI](https://locdev.app/es/docs/cli) se genera a partir de las definiciones de comandos.

| Área | CLI |
| --- | --- |
| Daemon y diagnóstico | `version`, `status`, `start`, `stop`, `restart`, `doctor` |
| Sitios y descubrimiento | `add`, `list`, `edit`, `up`, `down`, `reload`, `logs`, `remove`, `park`, `stack`, `setup` |
| Red y certificados | `domain`, `subdomain`, `route`, `dns`, `tls`, `forward`, `lan`, `tunnel`, `mobile`, `oauth` |
| Runtimes | `runtime`, `tools` |
| Servicios y datos | `service`, `db`, `env`, `mail`, `storage`, `webhook` |
| Herramientas de desarrollo | `new`, `config`, `email`, `debug`, `metrics`, `tinker`, `editor`, `mcp` |
| Código y automatización | `git`, `github`, `actions`, `deps`, `deploy`, `jobs`, `notifications`, `settings`, `startup`, `update` |

<a id="network"></a>

## Dominios y HTTPS

El proxy escucha en loopback y dirige los nombres de los sitios a los procesos de desarrollo, incluidos los WebSockets. `.localhost` funciona sin instalar una regla DNS. Para usar `.test`, revisa y aplica la configuración DNS. HTTPS usa una CA local cuya confianza es opcional y explícita.

Linux usa systemd-resolved cuando está disponible, macOS un resolver por dominio y Windows NRPT. Los cambios del sistema muestran un plan antes de solicitar privilegios. Las configuraciones de otras herramientas se notifican como conflictos, sin sustituirlas silenciosamente. El proxy usa HTTP 80 / HTTPS 443, con alternativas 7080 / 7443; Doctor explica los conflictos.

```sh
locdev dns status
locdev dns install
locdev tls status
locdev tls trust
```

<a id="development"></a>

## Arquitectura y desarrollo

El daemon concentra la lógica de negocio; la CLI y el escritorio envían solicitudes por IPC local. La lógica de dominio se divide en crates Rust. El escritorio usa Tauri, React y Tailwind; la documentación usa Next.js y next-intl.

```text
apps/locdev/       CLI + terminal UI
apps/desktop/      Tauri + React
apps/docs/         Next.js + next-intl
crates/            Rust: daemon, IPC, proxy, DNS, TLS, runtimes, tools
tools/definitions/ Framework definitions
```

Para compilar el código, instala Git, Rust estable ([rustup](https://rustup.rs)), Node.js 22.18+, pnpm (`npm install -g pnpm`; cambia solo a la versión indicada en cada `package.json`) y las herramientas de compilación de tu sistema:

```sh
# Debian, Ubuntu
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev

# Fedora
sudo dnf install webkit2gtk4.1-devel openssl-devel curl wget file libappindicator-gtk3-devel \
  librsvg2-devel libxdo-devel
sudo dnf group install "c-development"

# Arch
sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl appmenu-gtk-module \
  libappindicator-gtk3 librsvg xdotool

# macOS
xcode-select --install

# Windows: instala la carga de trabajo "Desarrollo para el escritorio con C++"
# https://visualstudio.microsoft.com/visual-cpp-build-tools/
```

Para abrir la aplicación desde el código: si LocDev está instalado, ciérralo antes desde su icono en la bandeja (cerrar la ventana no basta) y ejecuta `locdev stop`, porque ambos usan los mismos puertos y datos.

```sh
git clone https://github.com/trbros/locdev.git
cd locdev/apps/desktop
pnpm install
pnpm tauri dev   # la primera vez tarda varios minutos
```

`pnpm tauri dev` compila el daemon y la CLI, después la aplicación, y abre la ventana. Deja el terminal abierto; `Ctrl+C` cierra la aplicación. El daemon sigue sirviendo tus sitios: `./target/debug/locdev stop`, en la raíz del repositorio, lo detiene. En Windows, detenlo antes de volver a compilar, porque un programa en ejecución no se puede reemplazar.

Para usar datos separados de los tuyos, define `LOCDEV_HOME` con una carpeta vacía antes del último comando. Los puertos siguen siendo los mismos.

Otros comandos, en `apps/desktop` salvo indicación:

| Comando | Qué hace |
| --- | --- |
| `pnpm tauri build` | Instaladores para tu sistema, en `target/release/bundle` |
| `pnpm dev` | Solo la interfaz, en el navegador, con un daemon simulado |
| `cargo build` | Solo la CLI y el daemon, en `target/debug` (en la raíz) |
| `cargo test` | Las pruebas de Rust (en la raíz) |

Con `make` (Linux y macOS), `make setup` y `make app` hacen lo mismo desde la raíz, `make app-build` genera los instaladores y `make check` ejecuta las comprobaciones del repositorio. `make help` muestra el resto.

Para configurar y desplegar el sitio, lee [`apps/docs/README.es.md`](apps/docs/README.es.md).

<a id="security"></a>

## Privacidad, seguridad y limitaciones

- Los archivos de proyectos y datos de la aplicación son locales por defecto. Las consultas a registros, descargas de runtimes, GitHub, comprobaciones de vulnerabilidades, proveedores de deploy y túneles hacen conexiones cuando se usan. Un túnel expone deliberadamente un sitio fuera del equipo.

- El daemon se ejecuta como tu usuario. DNS y confianza de la CA solicitan privilegios por separado. Los secretos usan el keyring del sistema o un almacén en archivo configurado explícitamente; no incluyas `.env` ni credenciales en Git.

- El acceso a bases de datos está pensado para desarrollo. Las conexiones remotas requieren consentimiento explícito; el soporte TLS de bases de datos es limitado. Lee la [guía de seguridad](https://locdev.app/es/docs/security) antes de conectar datos sensibles.

- Las métricas solo cuentan el tráfico del proxy y desaparecen al reiniciar el daemon. Detectar un framework no significa que todas sus versiones se hayan probado en todos los sistemas.

- La verificación de firma del actualizador no implica que cada instalador tenga firma de código del sistema. Comprueba los archivos de la versión, los problemas conocidos y los requisitos de la plataforma.

<a id="community"></a>

## Contribuye y apoya

LocDev crece con la comunidad. **Si te ahorra tiempo, ayuda a que siga creciendo:** dale una estrella al repositorio, compártelo con otros desarrolladores, comunica bugs reproducibles, mejora traducciones y documentación, prueba en tu sistema o envía una pull request concreta.

[![GitHub Sponsors](https://img.shields.io/badge/GitHub%20Sponsors-bnacci-EA4AAA?logo=githubsponsors&logoColor=white)](https://github.com/sponsors/bnacci)
[![Buy Me a Coffee](https://img.shields.io/badge/Buy%20me%20a%20coffee-bnacci-FFDD00?logo=buymeacoffee&logoColor=black)](https://buymeacoffee.com/bnacci)

- [Cómo contribuir](https://locdev.app/es/contribute)
- [Bugs y solicitudes de funciones](https://github.com/trbros/locdev/issues)
- [Apoyo de la comunidad y al proyecto](https://locdev.app/es/donate)
- [Resolución de problemas y soporte](https://locdev.app/es/support)

Para apoyar el trabajo económicamente, patrocina a bnacci en [GitHub Sponsors](https://github.com/sponsors/bnacci) o en [Buy Me a Coffee](https://buymeacoffee.com/bnacci). Para vulnerabilidades, usa el [canal privado de seguridad](https://locdev.app/es/security) en lugar de una issue pública.

<a id="credits"></a>

## Desarrolladora y licencia

<a href="https://triooo.com.br"><picture><source media="(prefers-color-scheme: dark)" srcset="apps/docs/public/brands/triooo/triooo_logo_dark.svg" /><img src="apps/docs/public/brands/triooo/triooo_logo_light.svg" width="180" alt="triooo" /></picture></a>

Desarrollado y mantenido por **[triooo](https://triooo.com.br)**, junto con colaboradores de la comunidad.

LocDev se distribuye bajo la **[licencia Apache 2.0](LICENSE)**. Las dependencias conservan sus propias licencias. Los créditos de terceros están en la sección Acerca de la aplicación.
