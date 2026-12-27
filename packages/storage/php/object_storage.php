<?php
// @locdev/storage 0.1.0, https://locdev.app/docs/storage

namespace LocDev\Storage;

use Aws\S3\S3Client;

/**
 * Files in S3-compatible storage: LocDev's own server while you develop, and
 * Amazon S3, Cloudflare R2 or another service in production. The code is the
 * same; only the environment changes:
 *
 *   AWS_ACCESS_KEY_ID, AWS_SECRET_ACCESS_KEY, AWS_REGION   the account
 *   AWS_BUCKET                                             where files go
 *   AWS_ENDPOINT_URL_S3                                    not needed on Amazon S3
 *   AWS_USE_PATH_STYLE_ENDPOINT                            "true" for R2 and others
 *
 * LocDev sets them for the site it runs. In production, set them at your host.
 */

/** An upload that isn't allowed; its message is safe to show. */
final class UploadError extends \InvalidArgumentException {}

/** The SDK's client, made on first use. */
function s3(): S3Client
{
    static $client;
    // The SDK reads the keys from the environment by itself.
    $options = [
        'version' => 'latest',
        'region' => getenv('AWS_REGION') ?: 'us-east-1',
        'use_path_style_endpoint' => getenv('AWS_USE_PATH_STYLE_ENDPOINT') === 'true',
    ];
    if ($endpoint = getenv('AWS_ENDPOINT_URL_S3')) {
        $options['endpoint'] = $endpoint;
    }
    return $client ??= new S3Client($options);
}

/** Whether files go to LocDev's own server, on this computer. */
function isLocal(): bool
{
    return str_starts_with(getenv('AWS_ENDPOINT_URL_S3') ?: '', 'http://127.0.0.1:');
}

function bucket(): string
{
    return getenv('AWS_BUCKET')
        ?: throw new \RuntimeException("AWS_BUCKET isn't set: choose where this site's files go in LocDev, or set it at your host");
}

/** A key nobody can guess, that still ends in the file's name. */
function newKey(string $name, string $folder = 'uploads'): string
{
    $safe = substr(ltrim(preg_replace('/[^A-Za-z0-9_.-]+/', '-', $name), '-.'), -80);
    return $folder . '/' . bin2hex(random_bytes(16)) . '-' . ($safe ?: 'file');
}

/** Whether `$type` is in a list that may have "image/*". */
function accepted(string $type, array $types): bool
{
    return (bool) array_filter($types, fn ($t) => str_ends_with($t, '/*') ? str_starts_with($type, substr($t, 0, -1)) : $t === $type);
}

/**
 * Lets the browser send one file straight to the storage.
 *
 * The SDK for PHP signs neither the type nor the size of a link: whoever has
 * it can send something else. Call `checkUpload` when the key comes back.
 *
 * @param mixed $file what the browser says it will send: `name`, `type` and `size`
 */
function createUpload(
    mixed $file,
    array $types = ['image/*', 'application/pdf'],
    int $maxBytes = 10 * 1024 * 1024,
    string $folder = 'uploads',
    int $expiresIn = 300,
): array {
    ['name' => $name, 'type' => $type, 'size' => $size] = (is_array($file) ? $file : []) + ['name' => null, 'type' => null, 'size' => null];
    if (!is_string($name) || !is_string($type) || !is_int($size) || $size < 1) {
        throw new UploadError("Send the file's name, type and size.");
    }
    if (!accepted($type, $types)) {
        throw new UploadError("Files of type \"$type\" aren't accepted.");
    }
    if ($size > $maxBytes) {
        throw new UploadError('The file is larger than ' . intdiv($maxBytes, 1024 * 1024) . ' MB.');
    }
    $key = newKey($name, $folder);
    $command = s3()->getCommand('PutObject', ['Bucket' => bucket(), 'Key' => $key]);
    return [
        'key' => $key,
        'url' => (string) s3()->createPresignedRequest($command, "+$expiresIn seconds")->getUri(),
        'method' => 'PUT',
        'headers' => ['Content-Type' => $type],
    ];
}

/**
 * Looks at what was really sent, before you save the key with your data. A
 * file outside the limits is deleted.
 */
function checkUpload(string $key, array $types = ['image/*', 'application/pdf'], int $maxBytes = 10 * 1024 * 1024): array
{
    // Only keys that `newKey` made: nobody picks another file to delete.
    if (!preg_match('#^uploads/[0-9a-f]{32}-[A-Za-z0-9_.-]+$#', $key)) {
        throw new UploadError("That isn't an uploaded file.");
    }
    $file = s3()->headObject(['Bucket' => bucket(), 'Key' => $key]);
    [$size, $type] = [(int) $file['ContentLength'], (string) $file['ContentType']];
    if ($size > $maxBytes || !accepted($type, $types)) {
        deleteFile($key);
        throw new UploadError("The file sent isn't one of the accepted ones.");
    }
    return ['key' => $key, 'size' => $size, 'type' => $type];
}

/**
 * What an upload route answers: an HTTP status and the data to send as JSON.
 *
 * @param mixed $file the JSON the browser sent, decoded to an array
 * @param bool $allowed your answer to "may this visitor upload?"
 * @return array{int, array}
 */
function answerUpload(mixed $file, bool $allowed): array
{
    if (!$allowed) {
        return [403, ['error' => "You can't upload files."]];
    }
    try {
        $upload = createUpload($file);
    } catch (UploadError $e) {
        return [400, ['error' => $e->getMessage()]];
    }
    // `view` shows the file right after the upload.
    return [200, $upload + ['view' => fileUrl($upload['key'])]];
}

/** A link to a private file that stops working after `$expiresIn` seconds. */
function fileUrl(string $key, int $expiresIn = 3600): string
{
    $command = s3()->getCommand('GetObject', ['Bucket' => bucket(), 'Key' => $key]);
    return (string) s3()->createPresignedRequest($command, "+$expiresIn seconds")->getUri();
}

/** Saves a file your server already has (a string or an open stream). */
function saveFile(string $key, mixed $body, string $type = 'application/octet-stream'): string
{
    s3()->putObject(['Bucket' => bucket(), 'Key' => $key, 'Body' => $body, 'ContentType' => $type]);
    return $key;
}

function deleteFile(string $key): void
{
    s3()->deleteObject(['Bucket' => bucket(), 'Key' => $key]);
}

/** Every file under `$prefix`, a page at a time. */
function listFiles(string $prefix = ''): iterable
{
    foreach (s3()->getPaginator('ListObjectsV2', ['Bucket' => bucket(), 'Prefix' => $prefix]) as $page) {
        foreach ($page['Contents'] ?? [] as $file) {
            yield ['key' => $file['Key'], 'size' => (int) $file['Size'], 'modified' => $file['LastModified']];
        }
    }
}
