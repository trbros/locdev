# Solución de problemas

Empieza siempre por:

```bash
locdev doctor
```

![Doctor](screenshot:doctor)

## Corrige lo que LocDev puede corregir

```bash
locdev doctor --fix
```

Inicia el daemon si está detenido, recorre las comprobaciones que un comando de LocDev resuelve (el dominio `.test`, el HTTPS, un runtime que falta, [sitios de otra herramienta](/docs/parked-folders#vienes-de-laragon-herd-valet-o-xampp)) y pregunta antes de cada cambio. Si rechazas uno, sigue con el siguiente y al final vuelve a comprobar todo. Lo que depende de ti, como liberar un puerto, queda en la lista con sus instrucciones.

El primer `locdev start` en un equipo hace las mismas comprobaciones por sí solo y muestra únicamente lo que falta configurar. En la app, esos pasos están en el [Dashboard](/docs/app#primeros-pasos), y **Herramientas → Doctor** tiene un botón junto a cada comprobación que puede resolver.

## Qué se comprueba

| Comprobación                   | Qué significa                                                                                                                                                                 |
| ------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Daemon                         | Si la CLI puede hablar con `locdevd`, y si coinciden las versiones del protocolo.                                                                                             |
| LocDev folders                 | Si LocDev puede escribir en sus carpetas de configuración, datos, logs y ejecución.                                                                                           |
| Project permissions            | Si LocDev tiene permiso para leer la carpeta de cada proyecto.                                                                                                                |
| Project folders                | Si las carpetas registradas siguen existiendo.                                                                                                                                |
| HTTP proxy / HTTPS proxy       | Si el proxy está escuchando y si tuvo que pasar al puerto de respaldo (y por qué).                                                                                            |
| HTTP port 80 / HTTPS port 443  | Si los puertos están libres, en uso por el propio LocDev o por otro programa, y cuál es.                                                                                      |
| Local CA                       | Si el sistema confía en la CA local.                                                                                                                                          |
| Browser certificate stores     | Si Chrome/Firefox (Linux) confían en la CA.                                                                                                                                   |
| DNS server                     | Si el servidor de `*.test` está activo.                                                                                                                                       |
| .test resolver                 | A dónde va realmente `*.test`: LocDev, otra herramienta o ningún lugar.                                                                                                       |
| PHP, Composer, Node.js, npm    | Si LocDev o el sistema tiene cada uno, y si algún sitio registrado necesita uno que falta.                                                                                    |
| Runtimes de cada sitio         | Versión fijada que no está instalada, versión fuera del rango que declara el proyecto, versión sin soporte del publicador, gestor de paquetes que exige un runtime más nuevo. |
| Predeterminada de cada runtime | Si la predeterminada definida en `runtimes.toml` sigue instalada.                                                                                                             |
| Secrets vault                  | Si la clave del almacén de variables secretas es accesible (llavero o archivo).                                                                                               |
| Framework definitions          | La revisión de las definiciones en uso, su origen (integrada o descargada con firma verificada) y la última comprobación.                                                     |
| Sites from Laragon, Herd…      | Carpetas de Laragon, Herd, Valet, XAMPP, WampServer o MAMP que LocDev aún no sirve.                                                                                           |

## Problemas comunes

### `the daemon is not running`

```bash
locdev start
```

Si no arranca, revisa el log del daemon, `logs/locdevd.log` en la carpeta de datos (en Linux, `~/.local/share/locdev/logs/locdevd.log`; la tabla de carpetas está en [Configuración](/docs/configuration)).

### Puerto 80/443 en uso

Otra herramienta (Apache, nginx, Valet, Herd, Yerd…) ocupa el puerto. LocDev pasa a usar el 7080/7443 y lo muestra en la barra de estado. `doctor` dice qué programa es cuando el sistema lo permite; si es de otro usuario, muestra el comando que lo encuentra. Detén ese programa (o desactiva su inicio automático) y ejecuta `locdev restart`, o cambia `proxy.http_port` / `tls.https_port`.

### LocDev no puede escribir en sus carpetas

Normalmente, algún comando de LocDev se ejecutó una vez con `sudo` y los archivos que creó quedaron en manos del administrador. `doctor` muestra las carpetas y el comando que te las devuelve. LocDev nunca necesita `sudo`: pide permisos de administrador por sí mismo en los pocos pasos que los usan.

### `*.test → another tool`

Otra herramienta configuró el resolvedor para `.test`. El `doctor` muestra su archivo. Elimínalo si ya no usas esa herramienta y ejecuta `locdev dns install`.

### El navegador sigue avisando sobre el certificado

1. Comprueba que `locdev tls status` muestre `system trusted` y `browsers trusted`.
2. Reinicia el navegador por completo.
3. En Linux, instala `libnss3-tools` y vuelve a ejecutar `locdev tls trust`.

### Un proyecto Vite responde "Blocked request"

En los procesos que inicia LocDev, los nombres del sitio ya están permitidos (consulta [Servidores de desarrollo](/docs/servers)). Si ejecutas Vite fuera de LocDev, agrega `server: { allowedHosts: [".test"] }` al `vite.config`, o usa la URL `.localhost`.

### El sitio falla al iniciar

Abre el sitio en la aplicación o ejecuta `locdev logs <nombre>`. La salida del proceso muestra el error, por ejemplo una extensión de PHP que falta o una dependencia no instalada.
