<?php

// @locdev/subdomains 0.1.0, https://locdev.app/docs/subdomains

// Subdomains for apps that only route by path: `admin.shop.com/users` is
// answered by the app's own `/admin/users`. Same rules on your computer
// (`admin.shop.test`) and in production, no dependencies. First line of the
// front controller:
//
//     require __DIR__ . '/../subdomains/subdomains.php';

namespace LocDev\Subdomains;

/** Domains of this computer: LocDev serves a site at `<name>.test`. */
const LOCAL = ['test', 'localhost'];
const INTERNAL = '~^/(_next|_nuxt|_astro|_app|_svelte|_vercel|_image|_ipx|_server-islands|node_modules|\.well-known|\.svelte-kit|cdn-cgi)(/|$)|^/(@|__)~D';
const ASSET = '~\.(js|mjs|cjs|jsx|ts|mts|tsx|vue|svelte|astro|css|scss|sass|less|map|wasm|png|jpe?g|gif|svg|webp|avif|ico|bmp|woff2?|ttf|otf|eot|mp3|mp4|webm|ogg|webmanifest)$~iD';

function ends(string $text, string $end): bool
{
    return $end === '' || substr($text, -strlen($end)) === $end;
}

function under(string $path, string $base): bool
{
    return $path === $base || strncmp($path, "$base/", strlen($base) + 1) === 0;
}

/** `api` for `api.shop.com`; `''` on the site's own domain, `null` elsewhere. */
function subdomain_of(string $host, array $domains = []): ?string
{
    $name = preg_replace(['~:\d+$~D', '~\.$~D'], '', strtolower(trim($host)));
    $labels = explode('.', $name);
    foreach ($labels as $label) {
        if (strlen($label) > 63 || !preg_match('~^[a-z0-9]([a-z0-9-]*[a-z0-9])?$~D', $label)) {
            return null;
        }
    }
    if (strlen($name) > 253) {
        return null;
    }
    $own = null;
    foreach (array_map('strtolower', $domains) as $domain) {
        if (($name === $domain || ends($name, ".$domain")) && strlen($domain) > strlen((string) $own)) {
            $own = $domain;
        }
    }
    if ($own !== null) {
        return rtrim(substr($name, 0, -strlen($own)), '.');
    }
    if (count($labels) > 1 && in_array(end($labels), LOCAL, true)) {
        return implode('.', array_slice($labels, 0, -2));
    }
    return null;
}

/** The part of `$sub` the pattern's `*` stands for, or `null`. */
function matched(string $pattern, string $sub): ?string
{
    if ($pattern === '*') {
        return $sub;
    }
    if (strncmp($pattern, '*.', 2) !== 0) {
        return $pattern === $sub ? $sub : null;
    }
    $rest = substr($pattern, 1);
    return strlen($sub) > strlen($rest) && ends($sub, $rest) ? substr($sub, 0, -strlen($rest)) : null;
}

/** Exact names win, then the longest wildcard; `*` alone is the last. */
function rank(string $pattern): int
{
    if ($pattern === '*') {
        return 0;
    }
    return substr_count($pattern, '.') + 1 + (strncmp($pattern, '*.', 2) === 0 ? 0 : 1000);
}

/** `[subdomain, path the app should route]` for a request's host and URI. */
function resolve(string $host, string $uri, array $config): array
{
    $sub = (string) subdomain_of($host, $config['domains'] ?? []);
    $best = null;
    foreach (array_map('strval', array_keys($config['routes'] ?? [])) as $pattern) {
        // `www` is the site itself, unless a rule names it.
        if ($sub === '' || matched($pattern, $sub) === null || ($sub === 'www' && $pattern === '*')) {
            continue;
        }
        if ($best === null || rank($pattern) > rank($best)) {
            $best = $pattern;
        }
    }
    if ($best === null) {
        return [$sub, $uri];
    }
    $base = rtrim(str_replace(':subdomain', matched($best, $sub), $config['routes'][$best]), '/');
    $at = strcspn($uri, '?#');
    $path = substr($uri, 0, $at);
    if ($base === '' || strncmp($path, '/', 1) !== 0 || under($path, $base) || preg_match(INTERNAL, $path) || preg_match(ASSET, $path)) {
        return [$sub, $uri];
    }
    foreach ($config['ignore'] ?? [] as $entry) {
        if (under($path, rtrim($entry, '/'))) {
            return [$sub, $uri];
        }
    }
    $end = $path === '/' && empty($config['trailingSlash']) ? '' : $path;
    return [$sub, $base . $end . substr($uri, $at)];
}

/** Changes what the request looks like to the app. */
function apply(array $config): void
{
    [$sub, $uri] = resolve($_SERVER['HTTP_HOST'] ?? '', $_SERVER['REQUEST_URI'] ?? '/', $config);
    unset($_SERVER['HTTP_X_SUBDOMAIN']);
    if ($sub !== '') {
        $_SERVER['HTTP_X_SUBDOMAIN'] = $sub;
    }
    if ($uri === ($_SERVER['REQUEST_URI'] ?? '/')) {
        return;
    }
    $_SERVER['REQUEST_URI'] = $uri;
    if (isset($_SERVER['PATH_INFO'])) {
        $_SERVER['PATH_INFO'] = rawurldecode(substr($uri, 0, strcspn($uri, '?#')));
    }
}

if (PHP_SAPI !== 'cli' && is_file(__DIR__ . '/config.json')) {
    apply((array) json_decode((string) file_get_contents(__DIR__ . '/config.json'), true));
}
