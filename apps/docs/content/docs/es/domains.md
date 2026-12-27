# Dominios .test (DNS)

## Cómo funciona

El daemon ejecuta un servidor DNS mínimo en `127.0.0.1:10053`, solo en loopback. Responde `*.test → 127.0.0.1` a cualquier profundidad (`blog.test`, `api.blog.test`, `cliente1.tenants.blog.test`) y rechaza cualquier otra zona. Para que el sistema operativo lo consulte **solo** para `.test`, LocDev usa el mecanismo nativo de cada sistema:

| SO                       | Mecanismo                       | Dónde                                           |
| ------------------------ | ------------------------------- | ----------------------------------------------- |
| Linux (systemd-resolved) | dominio de enrutamiento `~test` | `/etc/systemd/resolved.conf.d/locdev-test.conf` |
| macOS                    | resolvedor por dominio          | `/etc/resolver/test`                            |
| Windows                  | regla NRPT                      | regla con el comentario `Managed by LocDev`     |

Un archivo `hosts` no sirve porque no admite comodines: cada sitio y subdominio nuevo exigiría otra edición como administrador. LocDev nunca lo edita.

DNS y enrutamiento son cosas distintas. El DNS hace que el nombre llegue a esta máquina; el proxy decide a qué sitio y puerto va cada nombre ([Subdominios](/docs/subdomains)). `locdev route <host>` muestra ambos pasos y el certificado de un nombre.

## Activación

```bash
locdev dns install
```

El comando muestra el script exacto y solo lo ejecuta con tu confirmación, mediante `sudo`. En la aplicación, lo mismo está en **Settings → dns**, con el aviso de autorización del sistema.

![Settings → dns: servidor, resolvedor del sistema y conflictos con otras herramientas.](screenshot:settings-dns)

![Nada se ejecuta antes de que veas el script y lo autorices.](screenshot:authorize-dns)

Para deshacerlo:

```bash
locdev dns uninstall
```

La desinstalación solo quita lo que lleva la marca `Managed by LocDev`.

## Sin configurar nada: `.localhost`

Mientras `*.test` no resuelve, las URL de los sitios usan `.localhost`, que Chrome, Firefox, Safari y Edge resuelven a la máquina local por su cuenta. El proxy atiende ambos sufijos: `blog.test` y `blog.localhost` llegan al mismo sitio.

## Lo que ya corre en un puerto

Un contenedor de Docker, un servidor que iniciaste en una terminal, cualquier programa con una página web en un puerto: LocDev pone delante una dirección `.test` con HTTPS, y tú sigues iniciándolo como siempre.

**El número del puerto ya es una dirección.** Con `*.test` configurado, `https://8001.test` abre lo que corre en el puerto 8001. No hay que añadir nada.

**Un nombre es más fácil de recordar.** En **Herramientas → Puertos locales** o en la terminal:

```bash
locdev forward                  # lo que está abierto en este equipo
locdev forward 8001 shop        # https://shop.test → puerto 8001
locdev forward 8001             # el nombre sale del contenedor o de la carpeta
locdev forward remove shop      # el programa sigue en marcha
```

![Puertos locales: tus direcciones y lo que está abierto en este equipo.](screenshot:ports)

- LocDev nunca inicia, detiene ni cambia el programa. La dirección se mantiene cuando se detiene y vuelve a funcionar cuando regresa.
- Los contenedores aparecen con el nombre que les da Docker. En Compose, el puerto tiene que estar publicado (`ports: ["8001:80"]`).
- Los WebSockets y todos los subdominios (`api.shop.test`) van al mismo puerto.
- Los servidores de desarrollo de Vite y webpack rechazan los nombres que no conocen. Cuando eso pasa, LocDev vuelve a pedir como `shop.localhost`, que sí aceptan.
- El puerto tiene que hablar HTTP simple. Un servidor que solo responde por HTTPS no funciona.
- Los puertos por debajo de 1024 y los que bloquean los navegadores (6000, por ejemplo) solo funcionan con un nombre.

> [!TIP]
> Algunas aplicaciones guardan su propia dirección en la configuración y la usan en los enlaces, como WordPress (`WP_HOME`) y Laravel (`APP_URL`). Cámbiala por `https://shop.test`. Si la aplicación sigue generando enlaces `http://`, haz que confíe en el proxy (`X-Forwarded-Proto`).

Para desactivar los números de puerto, usa `port_names = false` en el [`[proxy]`](/docs/configuration) de `config.toml`.

### LocDev pregunta cuando aparece un servidor

Cuando un contenedor o un servidor en una de tus carpetas de proyecto empieza a responder, LocDev se abre con una pregunta: ¿darle una dirección? El nombre ya viene escrito; puedes cambiarlo, dejarlo para después o pedir que no vuelva a preguntar por ese servidor.

![La pregunta sobre dos servidores que aparecieron.](screenshot:server-offer)

Pregunta una vez por servidor, con la app abierta (en la bandeja también cuenta). Para distinguir un servidor web de lo demás, envía al puerto una petición `HEAD /` hasta que responda. Las bases de datos, otras aplicaciones y los puertos temporales de las pruebas no cuentan. Desactívalo en **Herramientas → Puertos locales** o con `locdev forward ask off`; `on` también vuelve a preguntar por los que habías rechazado.

## Conflictos con otras herramientas

Si otra herramienta también reclama `.test` (por ejemplo un `yerd-test.conf` o `valet.conf` en systemd-resolved), LocDev muestra el archivo como conflicto, **pero nunca lo edita**. Con dos servidores para el mismo dominio, las consultas pueden volverse lentas o llegar a la herramienta equivocada; elimina el archivo de la otra si ya no la usas.

## Comprobar que funciona

El `doctor` resuelve un nombre aleatorio (`locdev-probe-<n>.test`) a través del sistema y verifica que haya llegado al servidor de LocDev. Así distingue tres situaciones:

- `*.test → LocDev`: todo bien;
- `*.test → another tool`: resuelve, pero mediante otra herramienta;
- `not resolving`: aún no configurado.

> [!NOTE]
> Vite bloquea los hosts desconocidos por defecto. En los procesos que inicia LocDev, se permiten los nombres del sitio (`blog.test` y `.blog.test`) mediante la variable `__VITE_ADDITIONAL_SERVER_ALLOWED_HOSTS`, sin tocar `vite.config`. Si ejecutas Vite fuera de LocDev, da una [dirección](#lo-que-ya-corre-en-un-puerto) a su puerto o agrega `server: { allowedHosts: [".test"] }`. `.localhost` siempre está permitido.

## Windows

En Windows la estrategia es NRPT (Name Resolution Policy Table), el enrutamiento por dominio del propio sistema:

- **Una regla para `.test` cubre todos los subdominios**, a cualquier profundidad. Es lo que el archivo `hosts` no puede hacer, y la razón por la que otras herramientas sufren con los comodines en Windows.
- **Solo afecta a `.test`:** el resto del DNS de la máquina sigue igual y no se modifica ningún adaptador de red.
- **La regla no admite puerto**, así que el servidor DNS de LocDev escucha en el puerto 53, que en Windows no requiere administrador. Prueba `127.0.0.1:53` y, si otro programa ya ocupa esa dirección (otro servidor DNS local, por ejemplo), pasa a una dirección de loopback propia, `127.53.0.1:53`. La regla apunta a la dirección que realmente quedó escuchando.
- Si luego ambas difieren, el `doctor` avisa y `locdev dns install` reescribe la regla. Las reglas NRPT de otras herramientas para `.test` aparecen como conflicto y nunca se modifican.
- **Chrome y Edge** detectan las reglas NRPT y, por ellas, dejan de usar su resolvedor propio y pasan por el de Windows. Esto está en el código de Chromium (`net/dns/public/win_dns_system_settings.cc` y `dns_config_service_win.cc`). Si el navegador tiene "DNS seguro" con un proveedor fijo, o si Firefox usa DNS sobre HTTPS, agrega `test` a las excepciones (en Firefox, `network.trr.excluded-domains`).
- **Instalar la regla requiere administrador.** La aplicación y la CLI muestran el script de PowerShell (`Add-DnsClientNrptRule`) antes de ejecutarlo, y Windows pide autorización (UAC).

> [!WARNING]
> El comportamiento en Windows se verificó en el código y en pruebas en Linux (el cambio de dirección funciona igual). Aún no se probó en un Windows real.
