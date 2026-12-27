# @locdev/storage 0.1.0, https://locdev.app/docs/storage
"""Files in S3-compatible storage.

LocDev's own server while you develop, and Amazon S3, Cloudflare R2 or another
service in production. The code is the same; only the environment changes:

    AWS_ACCESS_KEY_ID, AWS_SECRET_ACCESS_KEY, AWS_DEFAULT_REGION   the account
    AWS_BUCKET                                                     where files go
    AWS_ENDPOINT_URL_S3                                            not needed on Amazon S3
    AWS_USE_PATH_STYLE_ENDPOINT                                    "true" for R2 and others

LocDev sets them for the site it runs. In production, set them at your host.
"""

import os
import re
import uuid
from functools import lru_cache

import boto3
from botocore.config import Config


class UploadError(ValueError):
    """An upload that isn't allowed; its message is safe to show."""


@lru_cache(maxsize=1)
def s3():
    """The SDK's client, made on first use."""
    # boto3 reads the keys, the region and the endpoint from the environment.
    path_style = os.environ.get("AWS_USE_PATH_STYLE_ENDPOINT") == "true"
    return boto3.client(
        "s3",
        config=Config(
            signature_version="s3v4",
            s3={"addressing_style": "path" if path_style else "virtual"},
        ),
    )


def is_local():
    """Whether files go to LocDev's own server, on this computer."""
    return os.environ.get("AWS_ENDPOINT_URL_S3", "").startswith("http://127.0.0.1:")


def bucket():
    name = os.environ.get("AWS_BUCKET")
    if not name:
        raise RuntimeError("AWS_BUCKET isn't set: choose where this site's files go in LocDev, or set it at your host")
    return name


def new_key(name, folder="uploads"):
    """A key nobody can guess, that still ends in the file's name."""
    safe = re.sub(r"[^A-Za-z0-9_.-]+", "-", name).lstrip("-.")[-80:]
    return f"{folder}/{uuid.uuid4()}-{safe or 'file'}"


def create_upload(file, types=("image/*", "application/pdf"), max_bytes=10 * 1024 * 1024, folder="uploads", expires_in=300):
    """Lets the browser send one file straight to the storage.

    `file` is what the browser says it will send: a dict with `name`, `type`
    and `size`. The link works only for this type and this size.
    """
    file = file if isinstance(file, dict) else {}
    name, kind, size = file.get("name"), file.get("type"), file.get("size")
    if not isinstance(name, str) or not isinstance(kind, str) or type(size) is not int or size < 1:
        raise UploadError("Send the file's name, type and size.")
    if not any(kind.startswith(t[:-1]) if t.endswith("/*") else kind == t for t in types):
        raise UploadError(f'Files of type "{kind or "unknown"}" aren\'t accepted.')
    if size > max_bytes:
        raise UploadError(f"The file is larger than {max_bytes // 1024 // 1024} MB.")
    key = new_key(name, folder)
    url = s3().generate_presigned_url(
        "put_object",
        # Signed too, so the browser can't send another type or a bigger file.
        Params={"Bucket": bucket(), "Key": key, "ContentType": kind, "ContentLength": size},
        ExpiresIn=expires_in,
    )
    return {"key": key, "url": url, "method": "PUT", "headers": {"Content-Type": kind}}


def answer_upload(file, allowed, **options):
    """What an upload route answers: an HTTP status and the JSON to send.

    `file` is the JSON the browser sent; `allowed` is your answer to "may this
    visitor upload?".
    """
    if not allowed:
        return 403, {"error": "You can't upload files."}
    try:
        upload = create_upload(file, **options)
    except UploadError as error:
        return 400, {"error": str(error)}
    # `view` shows the file right after the upload.
    return 200, {**upload, "view": file_url(upload["key"])}


def file_url(key, expires_in=3600):
    """A link to a private file that stops working after `expires_in` seconds."""
    return s3().generate_presigned_url("get_object", Params={"Bucket": bucket(), "Key": key}, ExpiresIn=expires_in)


def save_file(key, body, content_type="application/octet-stream"):
    """Saves a file your server already has (bytes or an open file)."""
    s3().put_object(Bucket=bucket(), Key=key, Body=body, ContentType=content_type)
    return key


def delete_file(key):
    s3().delete_object(Bucket=bucket(), Key=key)


def list_files(prefix=""):
    """Every file under `prefix`, a page at a time."""
    for page in s3().get_paginator("list_objects_v2").paginate(Bucket=bucket(), Prefix=prefix):
        for f in page.get("Contents", []):
            yield {"key": f["Key"], "size": f["Size"], "modified": f["LastModified"]}
