// The standalone CLI, installed and updated by the script people run
// (install.sh, install.ps1): the latest release first, then this version over
// it, with a site and a database running.
//
//   node .github/scripts/install-cli.mjs --to target/debug     what CI has just built
//   node .github/scripts/install-cli.mjs --to assets           the files of a release
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { basename, join, resolve } from "node:path";
import { hashOf, latest, mac, options, root, run, sha256, step, test, until, win } from "./scenario.mjs";

const args = options();
const target = `${process.arch === "arm64" ? "aarch64" : "x86_64"}-${win ? "pc-windows-msvc" : mac ? "apple-darwin" : "unknown-linux-gnu"}`;
const exe = win ? ".exe" : "";
const archive = win ? ".zip" : ".tar.gz";

/** The archive of the new version: the one of the release, or one packed the same way. */
function files(base) {
  const from = resolve(args.to);
  const folder = join(base, "release");
  mkdirSync(folder);
  const released = readdirSync(from).find((f) => f.startsWith("locdev-v") && f.endsWith(target + archive));
  let tag = "v0.0.0-ci";
  if (released) {
    tag = released.slice("locdev-".length, -`-${target}${archive}`.length);
    cpSync(join(from, released), join(folder, released));
  } else {
    const name = `locdev-${tag}-${target}`;
    mkdirSync(join(folder, name));
    for (const bin of ["locdev", "locdevd"]) cpSync(join(from, bin + exe), join(folder, name, bin + exe));
    // Windows' own tar writes .zip files too.
    const tar = win ? "C:\\Windows\\System32\\tar.exe" : "tar";
    run(tar, [win ? "-acf" : "-czf", name + archive, name], { cwd: folder });
  }
  const name = `locdev-${tag}-${target}${archive}`;
  writeFileSync(join(folder, "SHA256SUMS"), `${hashOf(join(folder, name))}  ${name}\n`);
  return { folder, tag, name };
}

/** Serves a folder, as a mirror of the release (LOCDEV_BASE_URL). */
async function mirror(folder) {
  const server = createServer((request, response) => {
    const file = join(folder, basename(request.url));
    if (existsSync(file)) response.end(readFileSync(file));
    else response.writeHead(404).end();
  });
  await new Promise((done) => server.listen(0, "127.0.0.1", done));
  return { url: `http://127.0.0.1:${server.address().port}`, close: () => server.close() };
}

/** The script, without blocking this process, which may be serving the files. */
async function install(s, env) {
  const script = join(root, "apps", "locdev", "install", win ? "install.ps1" : "install.sh");
  const [program, before] = win ? ["powershell", ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]] : ["sh", []];
  const all = { ...s.env, LOCDEV_INSTALL_DIR: s.bin, ...env };
  // PowerShell 7, which runs CI's steps, leaves its modules here, and the older
  // one that comes with Windows can't load them.
  delete all.PSModulePath;
  const child = spawn(program, [...before, script], { env: all });
  let text = "";
  for (const out of [child.stdout, child.stderr]) out.on("data", (d) => (text += d));
  const code = await new Promise((done) => child.on("exit", done));
  console.log(text.trim());
  return { code, text };
}

/** Keeps a file in use for 15 seconds, as a daemon that takes long to end does. */
async function hold(file) {
  const open = `$f = [IO.File]::Open('${file}', 'Open', 'Read', 'Read'); 'held'; Start-Sleep 15; $f.Close()`;
  const child = spawn("powershell", ["-NoProfile", "-Command", open]);
  const ended = new Promise((done) => child.on("exit", done));
  await Promise.race([
    new Promise((done) => child.stdout.once("data", done)),
    ended.then(() => assert.fail(`could not hold ${file}`)),
  ]);
  return () => child.exitCode === null;
}

await test(args, async (s) => {
  s.bin = join(s.base, "bin");
  s.cli = join(s.bin, `locdev${exe}`);
  // It has the number of the release in it; the CLI can be the same one in two.
  const daemon = join(s.bin, `locdevd${exe}`);

  const from = args.from ?? (await latest());
  step(`Installing ${from}, as published`);
  assert.equal((await install(s, { LOCDEV_VERSION: from })).code, 0);
  s.start();
  await s.fill();

  const next = files(s.base);
  const server = await mirror(next.folder);
  const env = { LOCDEV_VERSION: next.tag, LOCDEV_BASE_URL: server.url };
  try {
    step("A file that isn't the published one is refused");
    const sums = join(next.folder, "SHA256SUMS");
    const good = readFileSync(sums);
    const installed = hashOf(daemon);
    writeFileSync(sums, `${sha256("other")}  ${next.name}\n`);
    const refused = await install(s, env);
    assert.notEqual(refused.code, 0);
    assert.match(refused.text, /checksum mismatch/);
    assert.equal(hashOf(daemon), installed, "the old program is untouched");
    await s.siteIsUp();
    writeFileSync(sums, good);

    step(`Updating to ${next.tag}, with everything running`);
    const old = s.running();
    const held = win && (await hold(daemon));
    assert.equal((await install(s, env)).code, 0);
    if (win) assert.ok(!held(), "the script waited for the file");
    assert.notEqual(hashOf(daemon), installed, "the program was replaced");
    // Windows can't replace a running program: there the script has stopped it.
    s.start(win ? "start" : "restart");
    const { pid } = await until("the new daemon answers", () => s.daemon());
    assert.ok(!old.pids.includes(pid), "it is another daemon");
    await s.gone({ pids: old.pids, ports: [] });
    await s.kept();
    await s.stops();
  } finally {
    server.close();
  }
});
