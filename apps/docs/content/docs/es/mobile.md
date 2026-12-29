# LocDev en el móvil

LocDev Mobile, la app para Android, habla con este equipo por tu red local: mira qué proyectos están en marcha, inícialos y detenlos, lee logs y correos capturados y, si lo permites, edita código, ejecuta comandos y actualiza paquetes. Nada pasa por un servidor nuestro.

> [!NOTE]
> LocDev Mobile llega muy pronto a Google Play. Necesita LocDev 0.23 o posterior en el ordenador. La versión para iPhone aún no tiene fecha.

## Emparejar

1. Pon el equipo y el móvil en la misma red.
2. En el equipo, abre **Configuración → Móvil**, permite que se conecten los móviles emparejados y elige **Mostrar el código**.
3. En la app, elige conectar un equipo y escanea el código. Para escribirlo, introduce la dirección y los seis dígitos, y comprueba que el móvil muestra los mismos caracteres que el equipo.

![El código y el QR que emparejan un teléfono](screenshot:phone-pair)

```bash
locdev mobile pair            # ve, inicia y detiene
locdev mobile pair --full     # también edita archivos y ejecuta comandos
locdev mobile list
locdev mobile access ID watch # quita el acceso completo
locdev mobile remove ID
locdev mobile off             # ningún móvil se conecta; se conservan los emparejados
```

El código sirve para un móvil y dura cinco minutos. Después, la app vuelve sola.

## Qué puede hacer el móvil

| Acceso   | Qué incluye                                                                                                                                                                             |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Normal   | proyectos, servicios, logs, peticiones, correos capturados, iniciar, detener, reiniciar, abrir en la red local                                                                          |
| Completo | todo eso, más archivos, terminal, bases de datos, procesos, actualización de paquetes, Git, GitHub, errores del código, copias de los servicios, diagnóstico, enlace público y webhooks |

![Un teléfono emparejado y su acceso](screenshot:phone)

> [!WARNING]
> El acceso completo tiene el mismo poder que tu terminal: quien tenga el móvil desbloqueado puede ejecutar comandos en tu equipo. Dáselo solo a tu propio móvil.

Puedes cambiar el acceso o desemparejar un móvil en cualquier momento, con efecto inmediato. **Si pierdes el móvil, desemparéjalo.** Ni con acceso completo un móvil puede emparejar otros, cambiar la contraseña de LocDev o apagarlo.

## En la app

- **Demostración**: antes de emparejar, toca **Ver una demostración** para conocer la app con proyectos inventados. No usa la red ni toca ningún equipo, y se va sola cuando emparejas el tuyo.
- **Varios equipos**: empareja los que quieras y cambia entre ellos con el nombre de la parte superior. Todos siguen conectados mientras la app está abierta.
- **Conexión**: al cerrar LocDev o el daemon, la app muestra al instante que el equipo se fue. Cuando vuelve, la app se reconecta sola. Cerrar solo la app de LocDev no detiene los sitios.
- **Terminal**: los shells de este equipo, en pestañas: bash, zsh y fish; en Windows, PowerShell, Símbolo del sistema, Git Bash y WSL. La terminal sigue abierta si se cae la conexión.
- **Archivos**: la lista muestra el tipo, el tamaño y la fecha de cada archivo, por nombre, fecha o tamaño. La ruta de arriba vuelve a cualquier carpeta. Las imágenes (PNG, JPEG, GIF, WebP, BMP, ICO y SVG) se abren con zoom. Markdown se abre listo para leer, con imágenes, tablas y código en color, y el lápiz cambia al texto. Los archivos que la app no muestra, como PDF, se pueden enviar a otra app del móvil, hasta 5 MB.
- **Editor**: colores para cada lenguaje y framework, detectados por el nombre y el contenido del archivo. En Android puedes abrir el archivo con otro editor instalado. Recibe los mismos bytes que tiene el equipo, y lo que guardes allí vuelve igual, incluso después de salir de la pantalla; sin conexión, llega cuando vuelva. La aplicación avisa cuando el equipo lo tiene. Si el archivo cambió en el equipo mientras tanto, no se sobrescribe nada: tu versión espera en el editor de la aplicación.
- **Debug Center**: los errores de tus proyectos, con los repetidos juntos, la petición y la pila de llamadas. Toca una línea de la pila para abrir el archivo donde está el error.
- **GitHub**: Actions, pull requests e issues del repositorio, con la cuenta conectada en el equipo. Puedes volver a ejecutar lo que falló o cancelar una ejecución.
- **Copias de los servicios**: haz una copia de los datos de una base o caché, o restaura una. El servicio se detiene un momento durante la copia.
- **Diagnóstico**: las mismas comprobaciones de `locdev doctor`: DNS, HTTPS, puertos, permisos y runtimes.
- **Acerca de**: en Configuración, muestra la versión de la app del móvil y las de la aplicación, el daemon y la CLI del equipo conectado.
- **Bloqueo**: en Configuración → Seguridad, la app pide la huella, el rostro o el PIN del móvil.

## Cómo está protegido

- LocDev escucha en el puerto 47831 solo mientras el acceso desde el móvil está activado, y solo responde a direcciones de red privada.
- La conexión está cifrada, y el móvil comprueba el certificado del equipo con la huella que lleva el QR.
- El equipo guarda solo un hash de la clave de cada móvil. El móvil guarda la clave en el almacén seguro del sistema.
- Cinco códigos erróneos cancelan el emparejamiento, y LocDev te avisa cuando se empareja un móvil.

Lo que la app guarda y envía está en la [privacidad de LocDev Mobile](/mobile-privacy).

## Si no se conecta

- El firewall del sistema puede pedir permiso para `locdevd`, o bloquearlo sin avisar. Permite el puerto TCP 47831 en redes privadas.
- Las redes de invitados y algunos routers impiden que los dispositivos se hablen. Prueba otra red.
- La dirección del equipo puede haber cambiado. La app busca el equipo en la misma red por su certificado; si no lo encuentra, empareja de nuevo.
- La app solo encuentra equipos por IPv4, y no por internet ni por una VPN con direcciones públicas.

El puerto está en [`config.toml`](/docs/configuration), en `[mobile]`; la app espera el 47831. La conexión se probó con el código de la propia app en un equipo, todavía no en móviles físicos.
