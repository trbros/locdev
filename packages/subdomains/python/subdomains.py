# @locdev/subdomains 0.1.0, https://locdev.app/docs/subdomains
"""Subdomains for apps that only route by path.

``admin.shop.com/users`` is answered by the app's own ``/admin/users``: the same
rules on your computer (``admin.shop.test``) and in production, no
dependencies. The rules live in ``config.json``, next to this file.
"""

import json
import re
from pathlib import Path

HEADER = "x-subdomain"
#: Domains of this computer: LocDev serves a site at ``<name>.test``.
_LOCAL = ("test", "localhost")
_LABEL = re.compile(r"[a-z0-9]([a-z0-9-]*[a-z0-9])?\Z")
_INTERNAL = re.compile(
    r"/(_next|_nuxt|_astro|_app|_svelte|_vercel|_image|_ipx|_server-islands|node_modules"
    r"|\.well-known|\.svelte-kit|cdn-cgi)(/|\Z)|/(@|__)"
)
_ASSET = re.compile(
    r"\.(js|mjs|cjs|jsx|ts|mts|tsx|vue|svelte|astro|css|scss|sass|less|map|wasm|png|jpe?g|gif|svg"
    r"|webp|avif|ico|bmp|woff2?|ttf|otf|eot|mp3|mp4|webm|ogg|webmanifest)\Z",
    re.I,
)


def load(path=None):
    """The rules, from ``config.json`` next to this file."""
    file = Path(path) if path else Path(__file__).with_name("config.json")
    return json.loads(file.read_text(encoding="utf-8"))


def subdomain_of(host, domains=()):
    """``api`` for ``api.shop.com``; ``""`` on the site's own domain, ``None`` elsewhere."""
    name = re.sub(r":\d+\Z", "", (host or "").strip().lower())
    name = name[:-1] if name.endswith(".") else name
    labels = name.split(".")
    if len(name) > 253 or not all(len(part) <= 63 and _LABEL.match(part) for part in labels):
        return None
    own = [d.lower() for d in domains if name == d.lower() or name.endswith("." + d.lower())]
    if own:
        return name[: -len(max(own, key=len))].rstrip(".")
    if len(labels) > 1 and labels[-1] in _LOCAL:
        return ".".join(labels[:-2])
    return None


def _match(pattern, sub):
    if pattern == "*":
        return sub
    if not pattern.startswith("*."):
        return sub if pattern == sub else None
    rest = pattern[1:]
    return sub[: -len(rest)] if len(sub) > len(rest) and sub.endswith(rest) else None


def _rank(pattern):
    if pattern == "*":
        return 0
    return len(pattern.split(".")) + (0 if pattern.startswith("*.") else 1000)


def _under(path, base):
    return path == base or path.startswith(base + "/")


def resolve(host, path, config):
    """``(subdomain, path the app should route)`` for a request's host and path."""
    sub = subdomain_of(host, config.get("domains") or ()) or ""
    routes = config.get("routes") or {}
    # `www` is the site itself, unless a rule names it.
    found = [p for p in routes if _match(p, sub) is not None and not (sub == "www" and p == "*")]
    if not sub or not found:
        return sub, path
    pattern = max(found, key=_rank)
    base = routes[pattern].replace(":subdomain", _match(pattern, sub)).rstrip("/")
    pathname, mark, query = path.partition("?")
    if (
        not base
        or not pathname.startswith("/")
        or _under(pathname, base)
        or _INTERNAL.match(pathname)
        or _ASSET.search(pathname)
        or any(_under(pathname, entry.rstrip("/")) for entry in config.get("ignore") or ())
    ):
        return sub, path
    end = "" if pathname == "/" and not config.get("trailingSlash") else pathname
    return sub, base + end + mark + query


class WSGI:
    """Django, Flask, Bottle, Pyramid…: ``application = WSGI(application)``."""

    def __init__(self, app, config=None):
        self.app = app
        self.config = config or load()

    def __call__(self, environ, start_response):
        host = environ.get("HTTP_HOST") or environ.get("SERVER_NAME")
        sub, path = resolve(host, environ.get("PATH_INFO") or "/", self.config)
        environ = {**environ, "PATH_INFO": path}
        environ.pop("HTTP_X_SUBDOMAIN", None)
        if sub:
            environ["HTTP_X_SUBDOMAIN"] = sub
        return self.app(environ, start_response)


class ASGI:
    """FastAPI, Starlette, Django (ASGI)…: ``app.add_middleware(ASGI)`` or ``ASGI(app)``."""

    def __init__(self, app, config=None):
        self.app = app
        self.config = config or load()

    async def __call__(self, scope, receive, send):
        if scope["type"] in ("http", "websocket"):
            name = HEADER.encode()
            headers = [(key, value) for key, value in scope["headers"] if key.lower() != name]
            host = next((v.decode("latin-1") for k, v in headers if k.lower() == b"host"), "")
            sub, path = resolve(host, scope["path"], self.config)
            if sub:
                headers.append((name, sub.encode()))
            scope = {**scope, "headers": headers}
            if path != scope["path"]:
                raw = scope.get("raw_path") or scope["path"].encode()
                scope["raw_path"] = resolve(host, raw.decode("latin-1"), self.config)[1].encode("latin-1")
                scope["path"] = path
        await self.app(scope, receive, send)
