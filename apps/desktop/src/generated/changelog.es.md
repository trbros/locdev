# Historial de cambios

[English](CHANGELOG.md) · [Português (Brasil)](CHANGELOG.pt-BR.md) · [Español](CHANGELOG.es.md) · [日本語](CHANGELOG.ja.md)

La primera versión pública de LocDev es la versión inicial 0.19.0: aplicación de escritorio 0.19.0 con daemon y CLI 0.18.0. Las versiones desde 0.1.0 pasaron por pruebas internas y con usuarios seleccionados y se reúnen en esta versión inicial. A partir de aquí, cada release tendrá su propia entrada.

El daemon/CLI y la aplicación de escritorio tienen versiones separadas: los cambios solo en la interfaz o el shell modifican la versión de la aplicación; los cambios en el daemon o la CLI modifican la suya. El título indica ambas cuando son distintas.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/). Secciones: Añadido, Modificado, Corregido, Seguridad y Cambios incompatibles. Los instaladores dependen de las [releases publicadas](https://github.com/trbros/locdev/releases). [Documentación completa](https://locdev.app/es/docs).

## [0.24.2] - 2027-01-02

App 0.24.2 con daemon y CLI 0.23.0.

### Seguridad

- Actualizamos las dos versiones de `zbus` del árbol de dependencias de Rust
  a **5.19.3** y **6.12.0** para corregir la vulnerabilidad descrita en el
  aviso `RUSTSEC-2026-0752`.
- Actualizamos `js-yaml` de 4.3.2 a **4.3.3** en el archivo de bloqueo de
  dependencias de la app de escritorio.
- En el código JavaScript de `@locdev/subdomains`, la eliminación de las
  barras finales de una ruta ahora se realiza en tiempo lineal, incluso
  cuando hay secuencias largas de barras.

### Modificado

- Las auditorías de dependencias de la app de escritorio y del sitio de
  documentación ahora se ejecutan en una tarea de CI independiente. Ambas
  pueden ejecutarse aunque falle la comprobación de Rust.
- Añadimos una guía de contribución, un código de conducta, créditos para
  los colaboradores, formularios para abrir incidencias y una lista de
  comprobación para las pull requests.

### Corregido

- El verificador de traducciones de la app ahora usa la serialización JSON
  para procesar textos entre comillas simples. Las pruebas de documentación
  comprueban que los enlaces de los archivos README usen HTTPS y apunten
  al dominio y a la ruta correctos de la documentación.

## [0.24.1] - 2026-12-30

App 0.24.1 con daemon y CLI 0.23.0.

### Corregido

- **Actualizar la CLI independiente en Windows** ya no falla a medias cuando el
  daemon tarda un momento en cerrarse: el script de instalación lo espera.

## [0.24.0] - 2026-12-30

App 0.24.0 con daemon y CLI 0.23.0.

### Añadido

- **Notificación del sistema cuando sale una versión nueva**, incluso con la
  app cerrada, y también para releases que solo cambian la app.
- **Actualizar ahora**: el aviso que aparece al abrir LocDev actualiza con un
  clic. Descarga la versión nueva con los sitios en marcha, detiene los sitios
  y el daemon, instala, abre LocDev de nuevo e inicia exactamente lo que
  estaba en marcha. Si la instalación falla, todo vuelve en la versión que
  tenías.

### Modificado

- LocDev busca versiones nuevas cada vez que se abre y cada 6 horas, en lugar
  de una vez al día.

### Corregido

- Windows: las bases de datos y otros servicios cuyo programa o carpeta va
  entre comillas (`C:\Program Files\…`) ahora arrancan, en vez de fallar al
  instante.
- MySQL: la dirección que muestra LocDev (`root` en `127.0.0.1`) conecta. Antes,
  el servidor la rechazaba.

### Seguridad

- La biblioteca de D-Bus que LocDev usa en Linux ya no falla ni agota la
  memoria cuando otro programa le envía un mensaje manipulado
  (RUSTSEC-2026-0740 y RUSTSEC-2026-0741).

## [0.23.0] - 2026-12-29

App 0.23.0 con daemon y CLI 0.22.0.

### Añadido

- **Subdominios para frameworks que no los tienen**: Next.js, Nuxt, SvelteKit,
  Astro, Express, Fastify, NestJS, Django, Flask, FastAPI, PHP y otros pueden
  responder a `admin.shop.test/users` con su propia ruta `/admin/users`, y a
  `acme.shop.test` con `/tenants/acme`. LocDev añade un pequeño código al
  proyecto, después de mostrarlo, y funciona igual en producción, sin LocDev ni
  dependencias. En Sitio → Configuración → subdominios, o
  `locdev subdomain setup`.
- **Subdominios en las comprobaciones de deploy**: la pestaña Deploy avisa
  cuando no están conectados a la app o no tienen dominio de producción.
- **Almacenamiento de archivos en tu equipo**: Herramientas → Almacenamiento o
  `locdev storage` activan un servidor compatible con S3 que comprueba las
  firmas de verdad, así que las subidas y los enlaces firmados funcionan sin
  cuenta. La pantalla muestra los archivos de cada sitio, con vista previa,
  enlaces firmados y el motivo de cada petición rechazada.
- **Código de subida para tu framework**: LocDev muestra y luego añade el código
  que firma las subidas, con el SDK oficial, para Next.js, Nuxt, SvelteKit,
  Astro, servidores Node.js, Django, Flask, FastAPI, Laravel, PHP, Rails y Go.
  Funciona igual en producción, sin LocDev.
- **Amazon S3, Cloudflare R2, DigitalOcean Spaces, Backblaze B2, Wasabi,
  Supabase y otros servicios compatibles con S3**: guarda una cuenta y úsala en
  un sitio. La clave secreta queda cifrada en la bóveda, y el sitio la recibe
  por el entorno.
- **Buscar e instalar paquetes**: la pestaña Dependencias y `locdev deps add`
  buscan en los registros oficiales (npm, Packagist, PyPI, RubyGems, crates.io,
  NuGet, Go) y muestran lo que cada uno puede verificar, las vulnerabilidades
  conocidas y el comando exacto antes de instalar. Los paquetes denunciados como
  malware se rechazan.
- **Webhooks**: Herramientas → Webhooks y `locdev webhook` muestran lo que cada
  sitio recibió de Stripe, GitHub, Mercado Pago, Shopify, Paddle, Slack y
  Standard Webhooks (Svix, Clerk, Resend), comprueban la firma y lo reenvían,
  editado o no, con una nueva y válida. Los ejemplos no necesitan cuenta.
- **LocDev en el móvil**: LocDev Mobile, la app para Android que llega muy
  pronto a Google Play, se empareja por código QR en la red local, con cifrado,
  y muestra, inicia y detiene proyectos. Guarda varios equipos y se reconecta
  solo cuando LocDev se abre. Con acceso completo también tiene una terminal
  con los shells del equipo, editor de código, vista de imágenes y Markdown,
  bases de datos, procesos, actualización de paquetes, Git, GitHub, errores del
  Debug Center, copias de los servicios, diagnóstico, enlace público y
  webhooks. Desactivado hasta que lo actives, en Configuración → Móvil o
  `locdev mobile`.
- **`locdev mcp`**: Claude Code, Cursor, Codex, VS Code y otros agentes ven tus
  sitios, errores, correos, webhooks y filas de la base, sin secretos ni
  escritura en bases de datos.
- **Una base de datos para cada rama**: un worktree nuevo puede recibir su propia
  copia de la base PostgreSQL, MySQL, MariaDB o SQLite local, eliminada con él
  (`locdev git worktree add --copy-db`).
- **`locdev.toml` y `locdev setup`**: haz commit de cómo se ejecuta el proyecto, y
  un clon pasa a ser un sitio en marcha con un comando, mostrado antes de
  ejecutarse.
- **Inicio de sesión social en `.test`**: una dirección de retorno en `localhost`
  que Google y otros aceptan, reenviada al sitio, y un proveedor de prueba que
  no necesita cuenta (`locdev oauth`).

### Corregido

- **La pestaña Entorno de un sitio** ya no falla con "undefined is not an
  object" cuando el sitio tiene variables compartidas y ninguna desactivada.
  Los ajustes del sitio tampoco fallan ya con los subdominios desactivados y
  sin reglas.
- **Compilar el código fuente**: `pnpm tauri dev` ya no se rinde mientras el
  daemon compila por primera vez, abre su propia ventana aunque el LocDev
  instalado esté en ejecución y funciona en la terminal de VS Code en snap.
  `pnpm tauri build` genera los instaladores sin la clave de las
  actualizaciones.

## [0.22.0] - 2026-12-27

App 0.22.0 con daemon y CLI 0.21.0.

### Añadido

- **Una dirección para lo que ya corre en un puerto**: un contenedor de Docker
  o un servidor iniciado en una terminal se abre en una dirección `.test` con
  HTTPS, sin que LocDev lo ejecute. El número funciona solo
  (`https://8001.test`), y Herramientas → Puertos locales o
  `locdev forward 8001 shop` le ponen nombre. La lista de puertos abiertos
  muestra el nombre de cada contenedor o programa.
- **LocDev pregunta cuando aparece un servidor**: cuando un contenedor o un
  servidor en una carpeta de proyecto empieza a responder, la app se abre y le
  ofrece una dirección, una vez por servidor. Se desactiva en Herramientas →
  Puertos locales o con `locdev forward ask off`.
- **Prepara este equipo**: el primer `locdev start` y el Dashboard muestran lo
  que falta configurar (`.test`, HTTPS, puertos 80 y 443), y
  `locdev doctor --fix` lo hace contigo, preguntando antes de cada cambio.
- **Vienes de otra herramienta**: LocDev encuentra los sitios de Laragon, Herd,
  Valet, XAMPP, WampServer y MAMP y los sirve donde están, sin tocar los
  archivos.

### Modificado

- Doctor dice qué programa ocupa el puerto 80 o 443, comprueba todas las
  carpetas de LocDev y si puede leer cada proyecto, y en la app tiene un botón
  junto a lo que puede resolver.

### Corregido

- Tras instalar una versión nueva encima, el daemon antiguo seguía en marcha y
  las novedades fallaban con un mensaje largo de "unknown request". Ahora la
  app lo avisa en cualquier pantalla, con un botón que lo reinicia.
- Doctor avisaba de que faltaba PHP, Composer, Node.js o npm aunque LocDev ya
  lo hubiera instalado.
- La interfaz de terminal perdía las barras invertidas de una ruta de Windows
  entre comillas.

## [0.21.0] - 2026-12-25

App 0.21.0 con daemon y CLI 0.20.0.

### Añadido

- **Abrir en el teléfono**: el sitio recibe una dirección en tu red local, con
  su código QR, para los dispositivos de la misma Wi-Fi. Los assets y el hot
  reload de Vite también funcionan ahí, incluso junto a Laravel. En el menú del
  sitio, en la barra de direcciones, en Herramientas → Túneles y con
  `locdev lan start|stop|list`.
- El Resumen de un sitio ofrece instalar las versiones que pide y que no están
  en este equipo: Node.js, PHP, npm, pnpm, Yarn, Bun y Composer. En la
  terminal, `locdev runtime install --site <sitio>`.
- LocDev descarga Bun y npm, en cualquier versión publicada, verificados como
  los demás. Herramientas → Instaladores instala Bun del mismo modo.
- El Resumen de un sitio muestra el README del proyecto.
- `.bun-version` y los lockfiles (`pnpm-lock.yaml`, `yarn.lock`, `bun.lock`)
  indican qué gestor de paquetes necesita el sitio.

### Modificado

- La pantalla de inicio ya no retiene un tiempo fijo, y su animación ya no
  ocupa el procesador. El daemon busca los runtimes en paralelo y recuerda el
  resultado.
- Las notificaciones se agrupan por sitio y, dentro, por tipo, con filtros y
  acciones por sitio. Las listas largas se cargan por partes, así que
  desplazarse no se traba.
- Los diálogos oscurecen la ventana en lugar de desenfocarla, algo lento sin
  una buena tarjeta gráfica.

### Corregido

- En Windows, LocDev podía dejar de responder durante varios segundos, justo
  después de iniciarse y cada dos minutos: retenía todo lo demás mientras
  consultaba a PowerShell por las direcciones `.test`.
- Detener LocDev con una creación de proyecto abierta en una terminal dejaba el
  daemon y ese programa en ejecución en segundo plano.
- La app se quedaba en la pantalla de inicio hasta su límite de 8 segundos en
  sistemas que no dibujan una ventana oculta: la ventana principal esperaba su
  propio primer fotograma.
- Vite y Angular (SSR) rechazaban la dirección `.test` del sitio ("Blocked
  request", error 400) si la configuración del proyecto no la permitía.
- Nuxt respondía 403 durante su primer build, en lugar de su página de carga.
- Nuevo proyecto: Symfony se detenía en una pregunta sobre Docker, y Nuxt con
  pnpm en la aprobación de los scripts de build.
- Las descargas fallaban detrás de un antivirus o un proxy de empresa que
  inspecciona HTTPS: LocDev ahora confía en los certificados en los que confía
  el sistema.
- Los enlaces de la documentación de Solid y SolidStart, que cambiaron con la
  versión 2 de Solid. Los proyectos nuevos con ella se reconocen y se ejecutan.

## [0.20.0] - 2026-12-25

App 0.20.0 con daemon y CLI 0.19.0.

### Modificado

- Herramientas → Instaladores usa el instalador del propio proyecto. En
  Windows: el script de uv, `rustup-init.exe` (Rust y Cargo no tenían comando
  ahí), Python con el gestor de instalación de python.org, el instalador de Git
  for Windows, el binario de la release de Symfony CLI, y pipx con pip. En
  macOS: el paquete de python.org, las Command Line Tools de Apple para Git y
  el script de Symfony. Las descargas de Rust, Symfony y Git for Windows se
  comprueban con el hash que publica el proyecto. winget, Scoop y Homebrew ya
  no hacen falta para ellos (Homebrew aún sí para pipx).
- Windows: la app añade su propia carpeta al `Path` del usuario la primera vez
  que se abre, y `locdev` funciona en cualquier terminal nueva, también en Git
  Bash. Configuración → Acerca de la quita, y sigue quitada.

### Corregido

- Windows: la CLI y el daemon no arrancaban sin el runtime de Visual C++ (no se
  encontró `VCRUNTIME140.dll`); ahora va incluido en ellos.
- Windows: el comando `locdev` fallaba cuando la carpeta del usuario lleva
  tilde en el nombre, y cambiar el `Path` expandía entradas como
  `%USERPROFILE%\bin`. Ya no pasa por un `locdev.cmd`.
- Windows: los colores se ven como colores, y no como códigos del tipo
  `←[32m`, en la consola clásica.
- Windows: instalar sobre un LocDev en ejecución, con el instalador de la app o
  con `install.ps1`, detiene antes el daemon en vez de fallar por el archivo en
  uso. Desinstalar también quita la carpeta del `Path`.
- Windows: el `python` vacío que abre Microsoft Store ya no cuenta como Python
  instalado.
- La app iba a tirones y usaba el procesador en reposo: cada pantalla se volvía
  a dibujar cada pocos segundos aunque no hubiera nada nuevo, y las luces de
  estado animaban una sombra en cada fotograma. Con el panel en reposo, ese
  trabajo es unas 10 veces menor.
- Configuración ya no congela la ventana mientras lee o cambia el inicio con el
  sistema.

## [0.19.2] - 2026-11-25

App 0.19.2 con daemon y CLI 0.18.2.

### Añadido

- Los instaladores tienen arte propio, hecho a partir del logo: un icono de
  instalador con una insignia de descarga y las imágenes de bienvenida y de
  las páginas en Windows (NSIS y MSI), y una ventana con una flecha hacia
  Aplicaciones en el `.dmg` de macOS.
- Las copias instaladas con el `.deb` o el `.rpm` se actualizan solas: la
  app instala el paquete de la release con la herramienta de paquetes del
  sistema, que pide tu contraseña (`pkexec`). Una copia instalada antes
  necesita una actualización manual.
- Herramientas → Instaladores: comandos de instalación para Python, pipx y
  Git en Windows y macOS.
- Los proyectos nuevos creados desde la app van por defecto a
  `~/LocDev/Sites` (se crea en el primer uso).
- Quitar un sitio puede también mover su carpeta a la papelera (una opción
  en el diálogo, `locdev remove <nombre> --delete-files`); se rechaza para
  una carpeta que contiene otros sitios, la carpeta personal o la raíz de un
  disco.
- Un sitio cuya carpeta se borra fuera de LocDev se detiene y se quita en
  segundos, con una notificación (no uno en un disco o recurso compartido
  desconectado).

### Modificado

- Proyecto nuevo: elegir un framework abre su formulario en una pantalla
  propia; al terminar, el sitio se inicia solo y su botón muestra En
  ejecución.
- Los instaladores se ejecutan sin las opciones que saltan sus preguntas
  (`--no-interaction` en `laravel new`, Composer y `artisan migrate`,
  `--yes` en `create-next-app` y `create-astro`, `--defaults` en
  `ng new`): lo que las elecciones de LocDev no responden, el instalador lo
  pregunta en la terminal, donde aparecen su salida y sus errores.
- Bun se instala con su propio script (en `~/.bun/bin`) en lugar de
  `npm install -g`, que requiere administrador con un Node.js del sistema.
  Rails se instala por usuario cuando la carpeta de gems de Ruby no admite
  escritura.

### Corregido

- Next.js con rewrites del middleware, como el prefijo de idioma de
  next-intl: un 500 por HTTPS (`Failed to proxy … EPROTO … wrong version
  number`) o un bucle de redirecciones (`ERR_TOO_MANY_REDIRECTS`) con el
  idioma predeterminado sin prefijo. El servidor de desarrollo ahora arranca
  con `--hostname localhost` (en 127.0.0.1 gracias a
  `NODE_OPTIONS=--dns-result-order=ipv4first`), así que Next ya no se hace
  proxy de esos rewrites a sí mismo. Los sitios guardados con el comando
  anterior pasan al nuevo cuando arranca el daemon.
- Hacer clic en una notificación del sistema (Linux) abre la app en lo que
  trata, como un clic en la lista de notificaciones: la pestaña del sitio,
  el mensaje del Mailbox, la actualización; un resumen de varias abre la
  lista.
- Interruptores: hacer clic en el texto de uno podía cambiar otro o ninguno
  en algunos motores web; ahora el texto cambia su propio interruptor. Los
  selects de Proyecto nuevo mostraban la opción elegida en inglés.
- pnpm 11 y posteriores no arrancaban (`SyntaxError: Invalid or
  unexpected token`): LocDev ejecutaba con Node.js el archivo provisional
  que trae el paquete. Ahora instala el binario nativo de pnpm, comprobado
  en el registro como el paquete, y reinstala las copias rotas al iniciar
  el daemon.
- El aviso de actualización mostraba "Invalid Date" junto a la versión.
- Al añadir un sitio, hacer clic en "Iniciar con LocDev" cambiaba "Iniciar
  ahora" (y hacer clic en un archivo de un commit marcaba el primero).
- Proyecto nuevo: elegir un framework desplaza hasta sus campos.
- Herramientas → Instaladores: Symfony CLI aparecía como no instalado
  después de su instalador (ahora usa `~/.config/symfony-cli/bin`); las
  herramientas de las carpetas de los instaladores pasaban por delante de
  los runtimes de LocDev; la lista vuelve a comprobar al terminar una
  instalación.
- Textos que solo aparecían en inglés: frameworks, opciones y herramientas
  en Proyecto nuevo e Instaladores, los pasos del plan, el aviso del almacén
  de secretos, la página de la CLI y etiquetas en todo el sitio web.
- Los sitios PHP abiertos por HTTPS (Laravel, Symfony, WordPress, Bedrock,
  PHP puro) enlazaban sus propios assets, fuentes y la barra de Symfony con
  `http://`, y el navegador los bloqueaba como _mixed content_. Todo sitio
  PHP carga ahora el `auto_prepend_file` de LocDev, que da a las peticiones
  que llegaron al proxy por HTTPS las variables de servidor que define un
  servidor TLS (`HTTPS`, `REQUEST_SCHEME`, `SERVER_PORT`). Ningún archivo
  del proyecto cambia.
- En una petición HTTPS, una redirección a `http://` en el mismo host pasa
  a apuntar a `https://`, así que las apps con una URL configurada en
  `http://` (el `WP_HOME` de Bedrock) ya no devuelven el navegador a HTTP.
- Laravel con el auxiliar Vite: en Vite 8.3 o posterior, la página cargaba
  sus assets desde `https://127.0.0.1:<puerto>`, que el certificado de Vite
  no cubría. El certificado ahora incluye `localhost`, `127.0.0.1` y `::1`.
- Nuxt 4.1 o posterior: la insignia de errores del modo dev
  (`/__nuxt_dev__/…`) respondía 403 en `<site>.test`.
- Django: los proyectos nuevos respondían 400 (`DisallowedHost`) en
  `<site>.test`. LocDev añade ahora `.test` a `ALLOWED_HOSTS` y el protocolo
  del proxy (`SECURE_PROXY_SSL_HEADER`) a la configuración de los proyectos
  nuevos, dentro de `if DEBUG:`; la nota para proyectos existentes indica
  qué añadir.
- ASP.NET Core: los assets estáticos respondían 500, porque `dotnet run
  --no-launch-profile` se ejecutaba en Production. LocDev define
  `ASPNETCORE_ENVIRONMENT=Development`, salvo que el sitio lo defina.
- NestJS: la creación del proyecto se detenía en las preguntas nuevas de
  Nest CLI (`@nestjs/observe`, skills de agentes).
- Bedrock: se detectaba como PHP genérico y se servía desde la raíz del
  proyecto en lugar de `web/`. Ahora es un sitio WordPress servido desde
  `web/`, y los proyectos nuevos reciben un `.env` con el `WP_HOME` del
  sitio.

## [0.19.1] - 2026-11-24

App 0.19.1 con daemon y CLI 0.18.1.

### Modificado

- Las URLs de los sitios siempre usan `.test`. Mientras `*.test` aún no
  resuelve, `<site>.localhost` sigue funcionando como alternativa.

### Corregido

- Windows: cuando otro programa (como Acrylic DNS Proxy) ocupa el puerto 53,
  el servidor DNS ahora lo indica en lugar de decir que necesita privilegios
  elevados, y Doctor sugiere liberar el puerto.
- Windows: rechazar la solicitud de administrador se informa como cancelado,
  y no como un cambio aplicado.

## [0.19.0] - 2026-11-24

Versión inicial. Aplicación 0.19.0 con daemon y CLI 0.18.0, para Linux (x86_64 y ARM64), macOS (Apple Silicon e Intel) y Windows, con código abierto bajo Apache 2.0.

### Añadido

#### Base

- Un daemon (`locdevd`) concentra las operaciones; la CLI (`locdev`) y la aplicación de escritorio (Tauri) comparten el protocolo. Las operaciones de la aplicación tienen comandos CLI, y `locdev` sin argumentos abre una interfaz de terminal a pantalla completa (`ctrl+p` accede a páginas, sitios y comandos).
- Ejecución nativa sin exigir Docker ni WSL. Proxy inverso HTTP, HTTPS y WebSockets, DNS para `*.test` (systemd-resolved, `/etc/resolver`, NRPT en Windows) y CA local con restricciones de nombres y certificados por sitio y subdominios profundos. `locdev doctor` comprueba la configuración y LocDev puede iniciarse al entrar en la sesión.
- Los cambios del sistema muestran un plan y requieren confirmación. Todo lo que LocDev escribe en el sistema lleva una marca; la desinstalación elimina solo lo marcado.

#### Sitios

- Detección mediante 46 definiciones de frameworks: Laravel, WordPress, Symfony, Next.js, Nuxt, Astro, SvelteKit, Vite, NestJS, Django, Flask, FastAPI, Rails, Go, Rust, .NET y otros. Las definiciones están firmadas y pueden actualizarse sin una nueva versión de la aplicación.
- Servidores de desarrollo supervisados con logs, reinicio con espera progresiva, CPU y memoria. El Vite auxiliar de Laravel solo se inicia tras tu decisión; se ofrecen procesos auxiliares por framework, como colas, Horizon, scheduler y Reverb.
- Sitios estáticos (`index.html`) en el servidor de LocDev: solo loopback, URL limpias, `404.html`, sin necesitar Python ni Node.
- Carpetas supervisadas: los proyectos dentro de una carpeta se convierten en sitios, siguiendo la creación y eliminación de carpetas.
- Subdominios por sitio con reglas para dirigirlos a otro puerto o proceso (`locdev subdomain`, `locdev route`).
- Pestañas de sitios con barra de direcciones, menú compartido entre el botón ⋯ y el clic derecho, y editor preferido: VS Code, Cursor, Windsurf, VSCodium, Zed, Sublime Text y JetBrains.
- Métricas por sitio (pestaña Métricas, `locdev metrics`): clases de estado, latencias p50/p95/p99, peticiones por minuto, rutas más visitadas y peticiones recientes, contadas por el proxy y guardadas solo en memoria.
- Laravel Tinker (pestaña Tinker, `locdev tinker`): ejecución de código o consola interactiva con el PHP y el entorno del sitio.

#### Runtimes

- Versiones de Node.js y PHP por sitio (fijada, predeterminada o del sistema), además de npm, pnpm, Yarn, Bun y Composer. Las descargas se instalan tras verificar el checksum publicado: Node.js de nodejs.org y PHP de StaticPHP (Linux/macOS) y windows.php.net (Windows).
- Detección de versiones instaladas mediante apt, Homebrew, nvm, fnm y PATH, sin eliminar versiones del sistema. Las predeterminadas también pueden usarse en el terminal (`locdev runtime terminal on`).
- Configuración de PHP por versión: memoria, subidas, límites de tiempo, OPcache y otras opciones. Cada cambio incluye revisión del diff, copia de seguridad, validación por PHP y reversión si PHP lo rechaza.
- Extensiones PHP: módulos cargados por cada PHP, archivos de la carpeta de extensiones sin cargar y, por sitio, extensiones obligatorias y recomendadas por los paquetes (`locdev runtime modules`, `locdev runtime extensions`).

#### Proyectos nuevos y herramientas

- Proyectos nuevos con los instaladores oficiales cuando están disponibles, con vista previa del comando y terminal en la aplicación: Laravel, Symfony, Bedrock, WordPress, Next.js, Vite, Vue, Angular, Nuxt, Astro, SvelteKit, NestJS, Django, Flask, FastAPI, Rust (Axum y Actix Web), Rails y ASP.NET Core. Creación opcional de una base de datos y registro como sitio. Las stacks sin generador adecuado reciben archivos iniciales mínimos.
- Laravel hace las preguntas de `laravel new` en el mismo orden: starter kit, stack, proveedor de autenticación, componentes Livewire de archivo único y equipos.
- Instaladores en la aplicación: PHP, Composer, Node.js y pnpm como runtimes verificados; instalador Laravel, Symfony CLI, Bun, uv, Poetry, rustup, WP-CLI, Git y SDK .NET con el comando documentado por su publicador para el sistema.

#### Servicios y datos

- Instancias gestionadas de PostgreSQL, MariaDB, MySQL, MongoDB, Redis y Valkey, cada una con datos, puerto, logs y copias de seguridad propios. Las descargas directas usan el SHA-256 publicado por la fuente. Otras instalaciones, como MySQL 8.0/8.4, Redis y más versiones de PostgreSQL/MongoDB, pueden usar Homebrew, apt o winget desde la aplicación.
- Database Manager (`locdev db`): tablas, filas, SQL con comprobaciones de sentencias destructivas y explorador de claves Redis/Valkey. Las credenciales permanecen en el daemon.
- Variables de entorno y secretos compartidos, inyectados en los procesos sin editar `.env`, con una bóveda cifrada.
- Mailbox: servidor SMTP de captura en loopback, con integración por framework.
- Email Studio: edición visual de plantillas, Mailables y componentes, conservando byte a byte el Blade fuera de los bloques gestionados, con vistas previas e historial.
- Config Files: formularios para opciones conocidas de configuración, edición de JSON y JS/TS sin ejecutar código del proyecto, historial y análisis.

#### Código, CI y deploy

- Git en la aplicación: cambios, commits, ramas, worktrees (cada rama como sitio), stashes y remotos. Las operaciones destructivas muestran las pérdidas, exigen una frase de confirmación y contraseña opcional y hacen una copia de seguridad antes.
- GitHub: cuenta en el keyring del sistema, issues, pull requests y ejecuciones de workflows.
- Editor de GitHub Actions: plantillas por stack, edición visual y YAML. Comprobaciones de seguridad y buenas prácticas con sugerencias de corrección. Instalación de actionlint desde la aplicación y versiones locales de cada workflow.
- Dependencias: actualizaciones, compatibilidad y vulnerabilidades mediante OSV, con planes de actualización confirmados por el usuario.
- Asistente de deploy: plataformas ordenadas por compatibilidad, comprobaciones de preparación y generación de `render.yaml`/`netlify.toml`; deploy, rollback y logs de Vercel/Netlify mediante sus API públicas.
- Túneles: comparte sitios activos mediante Cloudflare Quick Tunnel, con protección opcional por correo electrónico.

#### Depuración y aplicación

- Debug Center: excepciones, logs de error, respuestas HTTP 5xx, fallos de procesos y `dump()`/`dd()` de PHP, agrupados por problema con causas probables. Los secretos reconocibles se ocultan antes de guardar los eventos.
- Tareas en segundo plano y notificaciones en la aplicación, el sistema y el icono de la bandeja, con modo sin conexión y configuración por automatización.
- Aplicación en portugués de Brasil, inglés, español y japonés, temas claro/oscuro, barra de título y barras de desplazamiento propias, atajos editables y comprobaciones de accesibilidad WCAG 2.2 AA en las pantallas.
- Actualizaciones consultadas en GitHub Releases e instaladas por elección del usuario, con verificación de la clave de firma de LocDev. CLI independiente con `install.sh`/`install.ps1` y verificación de `SHA256SUMS`.
- Sitio de documentación en cuatro idiomas con tutoriales, referencia CLI generada del código y comparación con otras herramientas comprobada contra el repositorio.
