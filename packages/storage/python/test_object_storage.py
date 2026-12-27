"""What the browser gets to upload with, signed by boto3. No network: signing
is only a calculation. CI installs boto3 first."""

import os
import unittest
from urllib.parse import parse_qs, urlparse

os.environ.update(
    AWS_ACCESS_KEY_ID="key",
    AWS_SECRET_ACCESS_KEY="secret",
    AWS_REGION="us-east-1",
    AWS_DEFAULT_REGION="us-east-1",
    AWS_BUCKET="shop",
    AWS_ENDPOINT_URL_S3="http://127.0.0.1:4570",
    AWS_USE_PATH_STYLE_ENDPOINT="true",
)

from object_storage import answer_upload, is_local, new_key  # noqa: E402

PHOTO = {"name": "Café.png", "type": "image/png", "size": 5}


class Uploads(unittest.TestCase):
    def test_a_link_only_takes_the_type_and_the_size_that_were_signed(self):
        status, body = answer_upload(PHOTO, allowed=True)
        self.assertEqual(status, 200)
        url = urlparse(body["url"])
        self.assertEqual(url.path, f"/shop/{body['key']}")
        self.assertEqual(parse_qs(url.query)["X-Amz-SignedHeaders"], ["content-length;content-type;host"])
        self.assertTrue(is_local())

    def test_what_isnt_allowed_gets_no_link(self):
        self.assertEqual(answer_upload(PHOTO, allowed=False)[0], 403)
        for change in ({"type": "text/html"}, {"size": 11 * 1024 * 1024}, {"size": "5"}):
            self.assertEqual(answer_upload({**PHOTO, **change}, allowed=True)[0], 400, change)
        self.assertEqual(answer_upload(None, allowed=True)[0], 400)

    def test_a_key_never_leaves_its_folder(self):
        self.assertRegex(new_key("../../etc/passwd"), r"^uploads/[0-9a-f-]{36}-[\w-][\w.-]*$")


if __name__ == "__main__":
    unittest.main()
