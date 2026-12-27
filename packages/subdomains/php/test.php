<?php

// php test.php: the same cases as the other languages.

namespace LocDev\Subdomains;

require __DIR__ . '/subdomains.php';

$file = json_decode(file_get_contents(__DIR__ . '/../cases.json'), true);
$cases = $file['cases'];
$failed = 0;
$check = function ($got, $want, string $what) use (&$failed): void {
    if ($got !== $want) {
        $failed++;
        echo "FAIL $what: got ", json_encode($got), ', want ', json_encode($want), "\n";
    }
};
foreach ($cases as $case) {
    $check(resolve($case['host'], $case['url'], $file['config']), [$case['subdomain'], $case['path']], "$case[host] $case[url]");
}
$check(resolve('admin.shop.com', '/', ['trailingSlash' => true] + $file['config'])[1], '/admin/', 'trailingSlash');

$_SERVER = ['HTTP_HOST' => 'admin.shop.com', 'REQUEST_URI' => '/a?b=1', 'HTTP_X_SUBDOMAIN' => 'root'];
apply($file['config']);
$check([$_SERVER['REQUEST_URI'], $_SERVER['HTTP_X_SUBDOMAIN']], ['/admin/a?b=1', 'admin'], 'apply');
$_SERVER = ['HTTP_HOST' => 'shop.com', 'REQUEST_URI' => '/a', 'HTTP_X_SUBDOMAIN' => 'admin'];
apply($file['config']);
$check(isset($_SERVER['HTTP_X_SUBDOMAIN']), false, 'a forged header');

echo count($cases) + 3, ' checks, ', $failed, " failed\n";
exit($failed ? 1 : 0);
