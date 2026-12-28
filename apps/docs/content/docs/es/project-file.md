# Archivo del proyecto (locdev.toml)

Un `locdev.toml` en la raíz del repositorio dice cómo se ejecuta el proyecto: versiones, servicios, procesos y los comandos que lo preparan. Haz commit de él, y quien clone el proyecto lo pone en marcha con un comando:

```bash
git clone https://github.com/acme/tienda && cd tienda
locdev setup
```

`locdev setup` muestra todo antes y pregunta. Después registra el sitio, crea el `.env` si no existe, inicia los servicios y ejecuta los comandos de preparación en una terminal, donde puedes responder a sus preguntas. En la app, el **Resumen** de un sitio con este archivo tiene el botón **Preparar**.

> [!IMPORTANT]
> Los comandos vienen del repositorio y se ejecutan con tu usuario. Léelos como leerías sus scripts. `--yes` omite la pregunta: úsalo solo con un repositorio en el que confíes.

## Crear el archivo

`locdev setup --save` en la carpeta del sitio, o el botón de su **Resumen**, escribe el archivo con la configuración actual. Nunca reemplaza uno existente. A mano:

```toml
name = "tienda"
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

| Clave         | Qué es                                                             |
| ------------- | ------------------------------------------------------------------ |
| `name`        | el nombre del sitio: `tienda` responde en `https://tienda.test`    |
| `command`     | el servidor de desarrollo; `{port}` pasa a ser el puerto del sitio |
| `php`, `node` | las versiones que usa el proyecto                                  |
| `secure`      | `true`: solo HTTPS                                                 |
| `env`         | el archivo que se copia a `.env` si no hay uno                     |
| `setup`       | comandos que preparan un clon nuevo, en orden                      |
| `[tools]`     | versiones de pnpm, Yarn, Composer y otros                          |
| `[services]`  | bases de datos y cachés; `"*"` acepta cualquier versión            |
| `[processes]` | qué más se ejecuta con el sitio, como las colas                    |

Todas las claves son opcionales, y una desconocida se rechaza con un mensaje, para que un error al escribir no pase desapercibido.

## Conviene saber

- No pongas contraseñas ni claves aquí: el archivo va al repositorio. Usa `.env` o los [secretos](/docs/environment).
- Si un servicio no está instalado, se indica: instálalo en los servicios de la app y prepara el proyecto de nuevo.
- Un `.env` existente nunca se modifica.
