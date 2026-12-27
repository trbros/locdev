import json
import unittest
from pathlib import Path

from subdomains import ASGI, WSGI, resolve

CASES = json.loads((Path(__file__).parent.parent / "cases.json").read_text(encoding="utf-8"))
CONFIG = CASES["config"]


class Subdomains(unittest.TestCase):
    def test_every_host_and_path(self):
        for case in CASES["cases"]:
            with self.subTest(case):
                self.assertEqual(resolve(case["host"], case["url"], CONFIG), (case["subdomain"], case["path"]))

    def test_trailing_slash(self):
        self.assertEqual(resolve("admin.shop.com", "/", {**CONFIG, "trailingSlash": True})[1], "/admin/")

    def test_wsgi_drops_a_forged_header(self):
        seen = {}
        app = WSGI(lambda environ, _: seen.update(environ), CONFIG)
        app({"HTTP_HOST": "shop.com", "PATH_INFO": "/x", "HTTP_X_SUBDOMAIN": "admin"}, None)
        self.assertNotIn("HTTP_X_SUBDOMAIN", seen)
        app({"HTTP_HOST": "admin.shop.com", "PATH_INFO": "/x"}, None)
        self.assertEqual((seen["HTTP_X_SUBDOMAIN"], seen["PATH_INFO"]), ("admin", "/admin/x"))

    def test_asgi_path_and_raw_path(self):
        import asyncio

        seen = {}

        async def app(scope, receive, send):
            seen.update(scope)

        headers = [(b"host", b"admin.shop.com"), (b"x-subdomain", b"root")]
        scope = {"type": "http", "path": "/a b", "raw_path": b"/a%20b", "headers": headers}
        asyncio.run(ASGI(app, CONFIG)(scope, None, None))
        self.assertEqual((seen["path"], seen["raw_path"]), ("/admin/a b", b"/admin/a%20b"))
        self.assertEqual([v for k, v in seen["headers"] if k == b"x-subdomain"], [b"admin"])


if __name__ == "__main__":
    unittest.main()
