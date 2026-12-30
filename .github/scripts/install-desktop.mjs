// The desktop app, as people install it: the installer of the latest release
// first, then this version's over it with a site and a database running, and
// the uninstaller at the end. .deb on Linux, .exe on Windows, .dmg on macOS.
// It installs on this computer: for CI.
//
//   node .github/scripts/install-desktop.mjs --to <folder with the installer>
import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { download, hashOf, latest, mac, options, run, step, test, until, wait, win } from "./scenario.mjs";

const args = options();
const arm = process.arch === "arm64";

/** How each system installs and removes LocDev, and where it goes. */
const system = win
  ? {
      file: "_x64-setup.exe",
      folder: () => join(process.env.LOCALAPPDATA, "LocDev"),
      // /UPDATE is what the app's updater adds. It stops the daemon by itself, and
      // finds it by LOCDEV_HOME.
      install: (file, update, s) => run(file, update ? ["/S", "/UPDATE"] : ["/S"], { env: s.env }),
      async uninstall(folder, s) {
        run(join(folder, "uninstall.exe"), ["/S"], { env: s.env });
        // It goes on by itself, from a copy.
        await until("uninstalled", () => !existsSync(join(folder, "locdev-app.exe")));
      },
    }
  : mac
    ? {
        file: arm ? "_aarch64.dmg" : "_x64.dmg",
        folder: (s) => join(s.base, "Applications", "LocDev.app", "Contents", "MacOS"),
        install(file, _update, s) {
          const volume = join(s.base, "volume");
          const app = join(s.base, "Applications", "LocDev.app");
          mkdirSync(join(s.base, "Applications"), { recursive: true });
          run("hdiutil", ["attach", file, "-nobrowse", "-readonly", "-mountpoint", volume]);
          try {
            // As the Finder does: the new app takes the place of the old one.
            run("rm", ["-rf", app]);
            run("ditto", [join(volume, "LocDev.app"), app]);
          } finally {
            run("hdiutil", ["detach", volume, "-force"]);
          }
        },
        uninstall: (_folder, s) => run("rm", ["-rf", join(s.base, "Applications", "LocDev.app")]),
      }
    : {
        file: arm ? "_arm64.deb" : "_amd64.deb",
        folder: () => "/usr/bin",
        // The first one brings the libraries; the update is the command the app runs.
        install: (file, update) =>
          update ? run("sudo", ["dpkg", "-i", file]) : run("sudo", ["apt-get", "install", "-yq", file]),
        uninstall: () => run("sudo", ["apt-get", "remove", "-yq", "loc-dev"]),
      };

const exe = win ? ".exe" : "";

/** Opens the app and waits for the daemon it starts. Gives back how to close it. */
async function open(s) {
  const app = join(s.folderOfApp, `locdev-app${exe}`);
  // Linux runners have no screen and no session bus.
  const [program, before] =
    process.platform === "linux" ? ["dbus-run-session", ["--", "xvfb-run", "-a", app]] : [app, []];
  const child = spawn(program, before, { env: s.env, stdio: ["ignore", "pipe", "pipe"], detached: !win });
  let text = "";
  for (const out of [child.stdout, child.stderr]) out.on("data", (d) => (text += d));
  let code;
  child.on("exit", (c, signal) => (code = c ?? signal));
  try {
    await until("the app starts the daemon", () => {
      if (code !== undefined) throw new Error(`the app ended: ${code}`);
      return s.isRunning();
    });
    // It goes on after its first seconds.
    await wait(5000);
    assert.equal(code, undefined, "the app is still open");
  } catch (error) {
    console.log(text);
    throw error;
  }
  return async () => {
    if (win) spawnSync("taskkill", ["/PID", String(child.pid), "/F"]);
    else process.kill(-child.pid, "SIGTERM");
    await until("the app closes", () => code !== undefined, 15_000);
  };
}

await test(args, async (s) => {
  const to = resolve(args.to);
  const next = readdirSync(to).find((f) => f.startsWith("LocDev_") && f.endsWith(system.file));
  assert.ok(next, `no *${system.file} in ${to}`);

  const from = args.from ?? (await latest());
  step(`Installing the app of ${from}`);
  const previous = await download(from, `LocDev_${from.slice(1)}${system.file}`, s.base);
  system.install(previous, false, s);
  s.folderOfApp = system.folder(s);
  s.cli = join(s.folderOfApp, `locdev${exe}`);
  const programs = ["locdev-app", "locdevd", "locdev"].map((p) => join(s.folderOfApp, p + exe));
  // Not the CLI: it can be the same one in two releases.
  const before = programs.slice(0, 2).map(hashOf);
  let close = await open(s);
  await s.fill();
  const old = s.running();
  // The daemon and the sites go on without the window.
  await close();
  await s.siteIsUp();

  step(`Updating to ${next}, with everything running`);
  system.install(join(to, next), true, s);
  for (const [i, hash] of before.entries()) assert.notEqual(hashOf(programs[i]), hash, `${programs[i]} was replaced`);
  // Where the daemon outlived the installer, the app offers this as a button.
  if (s.isRunning()) s.locdev("stop");
  await s.gone({ pids: old.pids, ports: [] });
  close = await open(s);
  await s.kept();
  await close();
  await s.stops();

  step("Uninstalling removes the programs and keeps projects and data");
  await system.uninstall(s.folderOfApp, s);
  for (const file of programs) assert.ok(!existsSync(file), `${file} is gone`);
  s.keptOnDisk();
});
