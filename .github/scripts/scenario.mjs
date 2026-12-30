// What the install tests share: a LocDev in use (a site, a Node.js that LocDev
// downloaded, a database with data in it) and the questions asked about it
// before and after its programs are replaced. Everything is in a temporary
// LOCDEV_HOME, on ports the system chooses. Node.js only, no packages.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { connect } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

export const win = process.platform === "win32";
export const mac = process.platform === "darwin";
export const root = fileURLToPath(new URL("../..", import.meta.url));
const REPO = "trbros/locdev";
/** The Node.js line LocDev downloads for the site; the runner's own is another. */
const NODE = "22";
/**
 * GitHub's runners come with both databases, except the Macs. On Windows they
 * run as administrator, which PostgreSQL refuses.
 */
const DATABASE = win
  ? { kind: "mysql", client: "mysql.exe", args: (port, sql) => ["-h127.0.0.1", `-P${port}`, "-uroot", "-N", "-B", "-e", sql] }
  : {
      kind: "postgres",
      client: "psql",
      args: (port, sql) => ["-XAtq", "-v", "ON_ERROR_STOP=1", "-c", sql, `postgresql://locdev@127.0.0.1:${port}/postgres`],
    };
/** One site has an accent and a space in its path, as people's folders do. */
const FOLDER = "Loja do José";

export const wait = (ms) => new Promise((done) => setTimeout(done, ms));

/** Repeats `what` until it gives something true, or fails with `why`. */
export async function until(why, what, ms = 60_000) {
  const end = Date.now() + ms;
  let last;
  while (Date.now() < end) {
    try {
      const got = await what();
      if (got) return got;
    } catch (error) {
      last = error;
    }
    await wait(250);
  }
  throw new Error(`${why} (${ms / 1000} s)${last ? `: ${last.message}` : ""}`);
}

export function step(name) {
  console.log(`\n▸ ${name}`);
}

/** Runs a program, shows what it wrote if it fails, and gives back its output. */
export function run(program, args, options = {}) {
  const r = spawnSync(program, args, { encoding: "utf8", maxBuffer: 64 << 20, timeout: 300_000, ...options });
  if (r.error || r.status !== 0) {
    throw new Error(`${program} ${args.join(" ")}\n${r.error ?? `exit code ${r.status}`}\n${r.stdout}${r.stderr}`);
  }
  return r.stdout.trim();
}

/** The options of both tests. */
export function options() {
  const { values } = parseArgs({
    options: {
      // Where the new version is: target/debug, or the files of a release.
      to: { type: "string" },
      // The version people update from; the latest published one when omitted.
      from: { type: "string" },
      // For a computer that can't reach nodejs.org: leaves the runtime out.
      "no-downloads": { type: "boolean", default: false },
    },
  });
  if (!values.to) throw new Error("--to: the folder with the new version");
  return values;
}

/** The newest published release, by the page's redirect: the API has a limit per address. */
export async function latest() {
  const r = await fetch(`https://github.com/${REPO}/releases/latest`, { redirect: "manual" });
  const tag = r.headers.get("location")?.split("/tag/")[1];
  assert.ok(tag, "no published release to update from");
  return tag;
}

/** Downloads a file of a published release, checked against its SHA256SUMS. */
export async function download(tag, name, folder) {
  const get = async (file) => {
    const r = await fetch(`https://github.com/${REPO}/releases/download/${tag}/${file}`);
    assert.ok(r.ok, `${file} of ${tag}: ${r.status}`);
    return Buffer.from(await r.arrayBuffer());
  };
  const [file, sums] = await Promise.all([get(name), get("SHA256SUMS")]);
  const line = sums
    .toString()
    .split("\n")
    .find((l) => l.endsWith(name));
  assert.equal(sha256(file), line?.split(/\s+/)[0], `${name} is the published file`);
  const path = join(folder, name);
  writeFileSync(path, file);
  return path;
}

export const sha256 = (data) => createHash("sha256").update(data).digest("hex");
export const hashOf = (file) => sha256(readFileSync(file));

/** Every file of a folder and its hash. */
function contents(folder) {
  return readdirSync(folder, { recursive: true, withFileTypes: true })
    .filter((f) => f.isFile())
    .map((f) => join(f.parentPath, f.name))
    .sort()
    .map((f) => `${f} ${hashOf(f)}`);
}

/** Every process of the system: number and parent. */
function processes() {
  if (!win) {
    return run("ps", ["-eo", "pid=,ppid="])
      .split("\n")
      .map((l) => l.trim().split(/\s+/).map(Number));
  }
  const query = "Get-CimInstance Win32_Process | ForEach-Object { \"$($_.ProcessId) $($_.ParentProcessId)\" }";
  return run("powershell", ["-NoProfile", "-Command", query])
    .split(/\r?\n/)
    .map((l) => l.trim().split(" ").map(Number));
}

/** A process and everything it started. */
export function family(pid) {
  const all = processes();
  const out = [pid];
  for (const p of out) out.push(...all.filter(([n, parent]) => parent === p && !out.includes(n)).map(([n]) => n));
  return out;
}

const alive = (pids) => {
  const all = new Set(processes().map(([pid]) => pid));
  return pids.filter((p) => all.has(p));
};

const answers = (port) =>
  new Promise((done) => {
    const socket = connect({ port, host: "127.0.0.1" });
    socket.once("connect", () => done(true)).once("error", () => done(false));
    socket.setTimeout(2000, () => done(false));
  });

/** A temporary LocDev in use. */
export class Scenario {
  constructor({ downloads = true } = {}) {
    // Short on Unix: the path of the daemon's socket has a limit of ~100 bytes.
    this.base = realpathSync(mkdtempSync(join(win ? tmpdir() : "/tmp", "ld-")));
    this.home = join(this.base, "home");
    this.folder = join(this.base, FOLDER);
    this.downloads = downloads;
    this.env = { ...process.env, LOCDEV_HOME: this.home, LOCDEV_LOG: "info" };
    mkdirSync(join(this.home, "config"), { recursive: true });
    mkdirSync(this.folder);
    const free = "port = 0\n";
    writeFileSync(
      join(this.home, "config", "config.toml"),
      `[ports]\nstart = 28100\nend = 28150\n[proxy]\nhttp_port = 0\nfallback_port = 0\n[dns]\n${free}[tls]\nhttps_port = 0\nfallback_port = 0\n[env]\nkey_store = "file"\n[mail]\n${free}[storage]\n${free}[mobile]\n${free}`,
    );
    writeFileSync(
      join(this.home, "config", "settings.toml"),
      "[notifications]\nnative = false\n[automation]\nupdates = false\n",
    );
    writeFileSync(join(this.folder, "package.json"), '{ "name": "loja", "private": true }\n');
    if (downloads) writeFileSync(join(this.folder, ".node-version"), `${NODE}\n`);
    writeFileSync(join(this.folder, ".env"), "GREETING=Olá\n");
    writeFileSync(
      join(this.folder, "server.js"),
      'require("node:http").createServer((_, r) => r.end(process.version)).listen(process.env.PORT, "127.0.0.1");\n',
    );
  }

  /** Runs the CLI at `this.cli` and reads its JSON. */
  locdev(...args) {
    const out = run(this.cli, ["--json", ...args], { env: this.env });
    try {
      return JSON.parse(out);
    } catch {
      return out;
    }
  }

  /**
   * `start` or `restart`. Without pipes: on Windows the daemon inherits them,
   * and whoever reads them would wait for it to end.
   */
  start(command = "start") {
    const { status } = spawnSync(this.cli, [command], { env: this.env, stdio: "ignore", timeout: 60_000 });
    assert.equal(status, 0, `locdev ${command}`);
  }

  /** `status` leaves with an error code when there is no daemon to ask. */
  isRunning() {
    return JSON.parse(spawnSync(this.cli, ["--json", "status"], { env: this.env, encoding: "utf8" }).stdout).running;
  }

  daemon() {
    return this.locdev("status").daemon;
  }

  /** A site, a runtime and a database, all running. */
  async fill() {
    step("A site, a Node.js of its own and a database with data");
    if (this.downloads) this.locdev("runtime", "install", "node", NODE);
    this.locdev("add", this.folder, "--name", "loja", "--command", "node server.js", "--auto-start");
    // Registered and never started: an update must not start it.
    const idle = join(this.base, "parada");
    mkdirSync(idle);
    this.locdev("add", idle, "--name", "parada", "--command", "node -v");
    this.locdev("up", "loja");

    await this.addDatabase();
    await this.siteIsUp();
    this.before = this.state();
  }

  async addDatabase() {
    const { version } = this.daemon();
    if (win && version.localeCompare("0.23.0", "en", { numeric: true }) < 0) {
      // Fixed in the release that brought daemon 0.23.0.
      return console.log(`::notice::Daemon ${version} starts no database on Windows: left out`);
    }
    const { services } = this.locdev("service", "list");
    const installed = services.find((s) => s.kind === DATABASE.kind)?.installs[0];
    if (!installed) {
      assert.ok(mac, `this runner should have ${DATABASE.kind}`);
      return console.log("::notice::No PostgreSQL on this Mac: the database is left out");
    }
    this.client = join(installed.bin_dir, DATABASE.client);
    this.locdev("service", "create", "dados", "--service", DATABASE.kind, "--autostart", "--start");
    await this.databaseIsUp();
    this.sql("create schema loja; create table loja.pedidos (id int); insert into loja.pedidos values (1), (2), (3)");
  }

  database() {
    return this.locdev("service", "status").find((i) => i.name === "dados");
  }

  databaseIsUp() {
    return until("the database accepts connections", () => this.database()?.ready);
  }

  sql(query) {
    return run(this.client, DATABASE.args(this.database().port, query));
  }

  site(name = "loja") {
    return this.locdev("list").find((p) => p.name === name);
  }

  /** The site answers with the version of the Node.js that runs it. */
  siteIsUp() {
    return until("the site answers", async () => {
      const { direct_url, process } = this.site();
      return process.state === "running" && (await fetch(direct_url)).text();
    });
  }

  /** What an update has no business changing. */
  state() {
    const managed = this.locdev("runtime", "list")
      .flatMap((r) => r.versions.filter((v) => v.source !== "system").map((v) => `${r.kind} ${v.version} ${v.executable}`))
      .sort();
    return {
      projects: this.locdev("list").map((p) => [p.name, p.path, p.domain, p.port, p.command, p.auto_start]),
      runtimes: managed,
      files: contents(this.folder),
      ca: hashOf(join(this.home, "data", "tls", "ca.pem")),
    };
  }

  /** After uninstalling, with no program left to ask. */
  keptOnDisk() {
    assert.deepEqual(contents(this.folder), this.before.files);
    assert.match(readFileSync(join(this.home, "config", "projects.toml"), "utf8"), /name = "loja"/);
    if (this.client) assert.ok(existsSync(join(this.home, "data", "services", "instances", "dados", "data")));
  }

  /** After an update: everything is still there, and works. */
  async kept() {
    step("Projects, runtimes and data are the same, and back at work");
    assert.deepEqual(this.state(), this.before);
    const version = await this.siteIsUp();
    if (this.downloads) assert.match(version, new RegExp(`^v${NODE}\\.`), "the site runs on the Node.js LocDev installed");
    assert.notEqual(this.site("parada").process.state, "running", "what was stopped stays stopped");
    // Where the version before could not have one.
    if (!this.client) await this.addDatabase();
    if (this.client) {
      await this.databaseIsUp();
      assert.equal(this.sql("select count(*) from loja.pedidos"), "3");
    }
  }

  /** Everything the daemon started, and the ports it uses. */
  running() {
    const { pid, proxy } = this.daemon();
    const ports = [proxy.port, this.site().port];
    if (this.client) ports.push(this.database().port);
    return { pids: family(pid), ports };
  }

  /** `stop` leaves no process and no open port. */
  async stops(before = this.running()) {
    step("Stopping leaves nothing behind");
    // The daemon, the site and the database, at least.
    assert.ok(before.pids.length >= (this.client ? 3 : 2), `processes: ${before.pids}`);
    run(this.cli, ["stop"], { env: this.env });
    await this.gone(before);
    assert.equal(this.isRunning(), false);
  }

  async gone({ pids, ports }) {
    await until(`still running: ${pids}`, () => alive(pids).length === 0, 30_000);
    for (const port of ports) assert.equal(await answers(port), false, `port ${port} is closed`);
  }

  /** Shows the daemon's log if the test failed, stops what is left and cleans up. */
  end(failed) {
    if (failed) {
      const log = join(this.home, "logs", "locdevd.log");
      if (existsSync(log)) console.log(`::group::locdevd.log\n${readFileSync(log, "utf8").split("\n").slice(-150).join("\n")}\n::endgroup::`);
    }
    if (this.cli && existsSync(this.cli)) spawnSync(this.cli, ["stop"], { env: this.env });
    rmSync(this.base, { recursive: true, force: true, maxRetries: 10, retryDelay: 500 });
  }
}

/** Runs a test with a scenario, and always puts the computer back. */
export async function test(options, what) {
  const s = new Scenario({ downloads: !options["no-downloads"] });
  let failed = true;
  try {
    await what(s);
    failed = false;
    console.log("\n✓ Done");
  } finally {
    s.end(failed);
  }
}
