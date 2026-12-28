# Project file (locdev.toml)

A `locdev.toml` at the root of a repository says how the project runs: versions, services, processes and the commands that prepare it. Commit it, and whoever clones the project gets it running with one command:

```bash
git clone https://github.com/acme/shop && cd shop
locdev setup
```

`locdev setup` shows everything first and asks. Then it registers the site, creates `.env` when there is none, starts the services and runs the setup commands in a terminal, where you can answer their questions. In the app, the **Overview** of a site with this file has a **Set up** button.

> [!IMPORTANT]
> The commands come from the repository and run as your user. Read them as you would read its scripts. `--yes` skips the question: use it only with a repository you trust.

## Write it

**Write a locdev.toml from this site**, or `locdev setup --save` in its folder, writes the file from the current settings. It never replaces one that exists. By hand:

```toml
name = "shop"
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

| Key           | What it is                                               |
| ------------- | -------------------------------------------------------- |
| `name`        | the site's name: `shop` answers at `https://shop.test`   |
| `command`     | the development server; `{port}` becomes the site's port |
| `php`, `node` | the versions the project uses                            |
| `secure`      | `true`: HTTPS only                                       |
| `env`         | the file copied to `.env` when there is none             |
| `setup`       | commands that prepare a fresh clone, in order            |
| `[tools]`     | versions of pnpm, Yarn, Composer and others              |
| `[services]`  | databases and caches; `"*"` takes any version            |
| `[processes]` | what else runs with the site, like queues                |

Every key is optional, and an unknown one is refused with a message, so a typo doesn't go unnoticed.

## Good to know

- Don't put passwords or keys here: the file goes to the repository. Use `.env` or [secrets](/docs/environment).
- A service that isn't installed is pointed out: install it in **Services** and set the project up again.
- An existing `.env` is never changed.
