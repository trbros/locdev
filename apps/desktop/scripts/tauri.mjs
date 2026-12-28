// `pnpm tauri …`, with what a source checkout needs to work as is.

import { spawnSync } from "node:child_process";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const env = { ...process.env };

// The terminal of a VS Code installed with snap exports the snap's GTK paths,
// and the app would crash loading its libraries ("symbol lookup error").
if (env.SNAP) {
  const gtk =
    /^(SNAP|LOCPATH|GTK_(PATH|EXE_PREFIX|IM_MODULE_FILE)|GIO_MODULE_DIR|GSETTINGS_SCHEMA_DIR|GDK_PIXBUF_MODULE.*)$/;
  for (const name of Object.keys(env)) if (gtk.test(name)) delete env[name];
  if (env.XDG_DATA_DIRS_VSCODE_SNAP_ORIG) env.XDG_DATA_DIRS = env.XDG_DATA_DIRS_VSCODE_SNAP_ORIG;
}

const run = (script, ...rest) => {
  const { status } = spawnSync(process.execPath, [resolve(root, script), ...rest], {
    cwd: root,
    env,
    stdio: "inherit",
  });
  if (status !== 0) process.exit(status ?? 1);
};

// The first build of the daemon and the CLI takes minutes, and Tauri gives up
// on the dev server after three, so it can't be part of `beforeDevCommand`.
if (args[0] === "dev" && !args.includes("--help")) run("scripts/prepare-sidecars.mjs", "--debug");

// Only releases have the key that signs the updates; without it the build
// would end in an error, after making the installers.
if (args[0] === "build" && !env.TAURI_SIGNING_PRIVATE_KEY && !env.CI) {
  console.log("[tauri] no updater key: building the installers only");
  args.push("--config", JSON.stringify({ bundle: { createUpdaterArtifacts: false } }));
}

run("node_modules/@tauri-apps/cli/tauri.js", ...args);
