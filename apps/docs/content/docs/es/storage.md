# Almacenamiento de archivos

Muchos sitios envían archivos directamente del navegador a Amazon S3, Cloudflare R2 o un servicio parecido, y los muestran con **enlaces firmados**: direcciones que abren un solo archivo y dejan de funcionar al cabo de un tiempo. LocDev tiene su propio servidor de almacenamiento que hace lo mismo en tu equipo, para que crees y pruebes subidas sin cuenta, sin factura y sin internet.

- Habla la API de S3 y **comprueba las firmas de verdad** ([AWS Signature Version 4](https://docs.aws.amazon.com/AmazonS3/latest/API/sig-v4-authenticating-requests.html)). Un enlace vencido, alterado o de otro sitio se rechaza, como pasaría en producción.
- Tu sitio usa el **SDK oficial**. Pasar al servicio real cambia el entorno, no el código.
- Cada sitio tiene sus propias claves y su propio bucket.

## Activarlo en un sitio

En la app, abre **Herramientas → Almacenamiento**, elige el sitio y selecciona **LocDev, en este equipo**. En la terminal:

```bash
locdev storage use local tienda
```

Reinicia el sitio para que sus procesos reciban las variables:

| Variable                                                               | Qué es                                                                         |
| ---------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`                           | las claves del sitio                                                           |
| `AWS_REGION`, `AWS_DEFAULT_REGION`                                     | la región                                                                      |
| `AWS_BUCKET`                                                           | adónde van los archivos                                                        |
| `AWS_ENDPOINT_URL_S3`, `AWS_ENDPOINT`                                  | la dirección del servidor (no se define para Amazon S3)                        |
| `AWS_USE_PATH_STYLE_ENDPOINT`                                          | `true` cuando el bucket va en la ruta                                          |
| `AWS_REQUEST_CHECKSUM_CALCULATION`, `AWS_RESPONSE_CHECKSUM_VALIDATION` | `when_required`: otros servicios pueden no conocer los checksums nuevos de AWS |
| `FILESYSTEM_DISK`                                                      | `s3`, solo en Laravel                                                          |

Los SDK oficiales [leen el endpoint por sí solos](https://docs.aws.amazon.com/sdkref/latest/guide/feature-ss-endpoints.html). No se escribe nada en el `.env` del proyecto; con el almacenamiento activo, estas valen en lugar de las del mismo nombre que haya allí, y la pantalla dice cuáles son.

## Añadir el código de subida

**Código de subida…** (o `locdev storage setup tienda`) muestra el código para tu framework y los paquetes oficiales que necesita. No se escribe ni se instala nada hasta que lo confirmas, y `--dry-run` solo lo muestra. El código está comentado, es de tu proyecto y no necesita LocDev para funcionar.

| Proyecto                                                  | Qué hace LocDev                                                                                        |
| --------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| Next.js (App Router), Nuxt, SvelteKit, Astro              | crea la ruta de subida, el código que firma y una función para la página                               |
| Next.js (Pages Router)                                    | crea el código que firma y muestra la ruta que hay que añadir                                          |
| Express, Fastify, NestJS, Hono, Koa, Elysia, Node.js puro | crea el código que firma y muestra la ruta que hay que añadir                                          |
| Django, Flask, FastAPI                                    | crea `object_storage.py` y muestra la ruta que hay que añadir                                          |
| Laravel                                                   | configura el disco `s3` por el entorno y muestra una ruta con `temporaryUploadUrl`                     |
| PHP                                                       | crea `object_storage.php` y muestra la ruta que hay que añadir                                         |
| Ruby on Rails                                             | muestra la configuración de Active Storage                                                             |
| Go                                                        | crea el paquete `storage` y muestra la ruta que hay que añadir                                         |
| .NET y otros stacks                                       | solo las variables; aún no hay código de LocDev                                                        |
| React, Vue y otras apps sin servidor                      | solo las variables: los enlaces se firman en un servidor, porque las claves en una página son públicas |
| WordPress                                                 | solo las variables: enviar las subidas a un bucket es trabajo de un plugin                             |

En la página, con el código JavaScript:

```js
import { uploadFile } from "../storage/browser.mjs";

const { key, view } = await uploadFile(input.files[0]);
image.src = view; // guarda `key` con tus datos y crea un enlace nuevo cuando lo necesites
```

> [!IMPORTANT]
> La ruta que escribe LocDev acepta subidas **solo con el almacenamiento local** (`allowed: isLocal()`). Antes de desplegar, pon ahí tu comprobación de inicio de sesión. Hasta entonces, nadie puede subir archivos en producción.

## Ver los archivos

**Herramientas → Almacenamiento → Archivos** muestra lo que subió cada sitio, por carpeta, con vista previa de imágenes y textos. Puedes enviar y borrar archivos, y copiar, abrir o descargar uno con un enlace firmado que dura de 1 minuto a 7 días. **Peticiones recientes** muestra lo que respondió el servidor y, cuando rechazó algo, el motivo: enlace vencido, otro tipo, otro tamaño, clave incorrecta.

![Los archivos del sitio con vista previa y las solicitudes que recibió el servidor](screenshot:storage)

```bash
locdev storage files tienda --prefix uploads/
locdev storage link uploads/foto.png --site tienda --minutes 10
locdev storage put foto.png tienda --as uploads/foto.png
locdev storage requests tienda
```

## Usar el servicio real

Para probar un sitio con el servicio real, añade una cuenta en **Herramientas → Almacenamiento → Cuentas** y elígela en el sitio. El bucket ya tiene que existir.

| Servicio                                                                                      | Además de la clave de acceso, necesita |
| --------------------------------------------------------------------------------------------- | -------------------------------------- |
| [Amazon S3](https://docs.aws.amazon.com/IAM/latest/UserGuide/id_credentials_access-keys.html) | la región                              |
| [Cloudflare R2](https://developers.cloudflare.com/r2/api/tokens/)                             | el ID de la cuenta                     |
| [DigitalOcean Spaces](https://docs.digitalocean.com/products/spaces/how-to/manage-access/)    | la región                              |
| [Backblaze B2](https://www.backblaze.com/docs/cloud-storage-call-the-s3-compatible-api)       | la región                              |
| [Wasabi](https://docs.wasabi.com/docs/creating-a-new-access-key)                              | la región                              |
| [Supabase Storage](https://supabase.com/docs/guides/storage/s3/authentication)                | la región y la referencia del proyecto |
| Otro servicio compatible con S3 (MinIO, RustFS, Garage…)                                      | el endpoint y la región                |

```bash
locdev storage connect r2 --provider r2 --account 0123abcd --key-id ID_DE_LA_CLAVE < secreto.txt
locdev storage test r2 --bucket fotos
locdev storage use r2 tienda --bucket fotos
```

La clave secreta queda cifrada en [la bóveda de LocDev](/docs/environment) y no se vuelve a mostrar; los procesos del sitio la reciben por el entorno. Crea una clave que solo abra ese bucket. Lo que borras en esta pantalla se borra en el servicio real.

Un bucket real también necesita una regla CORS antes de que un navegador pueda enviarle archivos. El código de subida muestra la regla, y el almacenamiento local no la necesita. En tu hosting, define las mismas variables con los valores de la cuenta de producción.

## Conviene saber

- **El tamaño y el tipo en el enlace:** el código JavaScript y el de Python firman ambos, así que otro tipo o un archivo mayor se rechaza. El SDK de Go firma solo el tamaño, y el de PHP y Laravel, ninguno de los dos. En esos casos, comprueba el archivo después de la subida; el código que añade LocDev tiene una función para ello (`CheckUpload`, `checkUpload`), y en Laravel usa `Storage::mimeType($key)` y `Storage::size($key)`.
- **Solo en este equipo:** el servidor escucha en `127.0.0.1`. Un móvil de la red o un visitante de un [túnel](/docs/tunnels) abre el sitio, pero no las subidas.
- En un sitio HTTPS, Chrome registra un aviso de contenido mixto para las imágenes de `127.0.0.1` y las muestra igualmente. Safari y Firefox no se probaron.
- Los archivos están en la carpeta de datos de LocDev, en `storage/buckets`. Desactivar el almacenamiento o quitar el sitio no los borra.
- Es un servidor para desarrollo: no tiene versionado, políticas de acceso, alojamiento web ni eventos.
- R2 no acepta [subidas por formulario HTML (POST)](https://developers.cloudflare.com/r2/api/s3/presigned-urls/); usa el `PUT` firmado, como hace el código de LocDev.
- Cloudinary, Vercel Blob, Azure Blob Storage y la API propia de Google Cloud Storage no usan la API de S3 y no están incluidos.
- Las pruebas de LocDev usan el servidor local y los SDK oficiales. Las cuentas de los servicios reales siguen la documentación de cada uno y no se probaron con una cuenta activa.

El puerto y la opción de apagar el servidor están en [`config.toml`](/docs/configuration), en `[storage]`.
