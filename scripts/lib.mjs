import { spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";

export const root = resolve(import.meta.dirname, "..");

export function attempt(command, args, options = {}) {
  return spawnSync(command, args, {
    cwd: root,
    encoding: "utf8",
    stdio: "pipe",
    timeout: 600_000,
    maxBuffer: 16 * 1024 * 1024,
    ...options,
  });
}

export function run(command, args, options = {}) {
  const result = attempt(command, args, options);
  if (result.error) throw result.error;
  if (result.status !== 0) {
    throw new Error(`${command} ${args.join(" ")} failed:\n${result.stdout ?? ""}${result.stderr ?? ""}`);
  }
  return result.stdout?.trim() ?? "";
}

const git = (project, ...args) => run("git", args, { cwd: project });

// why: one hash of the commit and everything Git sees as changed or new, so a check's result is kept for exactly the tree it ran on.
export function treeFingerprint(project = root) {
  const hash = createHash("sha256")
    .update(attempt("git", ["rev-parse", "HEAD"], { cwd: project }).stdout ?? "")
    .update(git(project, "diff", "--binary"))
    .update(git(project, "diff", "--cached", "--binary"));
  for (const file of git(project, "ls-files", "--others", "--exclude-standard", "-z").split("\0").filter(Boolean)) {
    hash.update(file).update(readFileSync(resolve(project, file)));
  }
  return hash.digest("hex");
}

const checkedFile = (project) => resolve(project, git(project, "rev-parse", "--git-path", "spur-checked.json"));

export function checked(project = root) {
  const file = checkedFile(project);
  return existsSync(file) ? JSON.parse(readFileSync(file, "utf8")) : {};
}

export function recordChecked(fingerprint, ok, project = root) {
  writeFileSync(checkedFile(project), JSON.stringify({ fingerprint, ok }));
}

export const readConfig = (name) => JSON.parse(readFileSync(join(root, name), "utf8"));

export const targetDir = (project = root, target = process.env.CARGO_TARGET_DIR ?? "target") =>
  resolve(project, target);

// why: Cargo names a binary after its package and puts the dev profile's output in debug/.
export const binaryPath = (name, profile, project = root, target = undefined) =>
  join(targetDir(project, target), profile === "dev" ? "debug" : profile, name);

// why: `shipped` leaves out the app's default `dev` feature, which holds what only a developer starts (crates/spur-app/Cargo.toml); only the bundle asks for it, since every tool here starts the app through a flag or a switch that `dev` reads.
export function build(profile, features = [], shipped = false) {
  const name = readFileSync(join(root, "crates/spur-app/Cargo.toml"), "utf8").match(/^name = "([^"]+)"/m)[1];
  const chosen = [
    ...(shipped ? ["--no-default-features"] : []),
    ...features.flatMap((feature) => ["--features", feature]),
  ];
  run("cargo", ["build", "--locked", "-p", name, "--profile", profile, ...chosen], {
    stdio: "inherit",
    timeout: undefined,
  });
  return binaryPath(name, profile);
}

export function runeSource() {
  const packages = JSON.parse(run("cargo", ["metadata", "--locked", "--format-version", "1"])).packages;
  const manifest = packages.find((entry) => entry.name === "rune")?.manifest_path;
  if (!manifest) throw new Error("Cargo.toml has no rune dependency.");
  return resolve(dirname(manifest), "../..");
}

export function options(argv, { flags = [], values = [], positional = 0, usage }) {
  const fail = (message) => {
    throw new Error(`${message}. Usage: ${usage}`);
  };
  const parsed = { positional: [] };
  for (let index = 0; index < argv.length; index++) {
    const [, name, inline] = argv[index].match(/^--([a-z][a-z-]*)(?:=(.*))?$/) ?? [];
    if (!name) parsed.positional.push(argv[index]);
    else if (flags.includes(name) && inline === undefined) parsed[name] = true;
    else if (values.includes(name)) {
      const value = inline ?? argv[++index];
      if (!value || value.startsWith("--")) fail(`--${name} needs a value`);
      parsed[name] = value;
    } else fail(`Unknown option ${argv[index]}`);
  }
  if (parsed.positional.length > positional) fail(`Unexpected argument ${parsed.positional[positional]}`);
  return parsed;
}

export async function withPreferences(body) {
  const folder = mkdtempSync(join(tmpdir(), "spur-prefs-"));
  try {
    return await body(folder, { ...process.env, RUNE_PREFS_DIR: folder });
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

const delay = (ms) => new Promise((done) => setTimeout(done, ms));
const READY_TIMEOUT = 15_000;

// why: Rune writes a file into RUNE_READY_DIR once the first window's on_ready returns.
export async function launch(binary, args, env) {
  const ready = mkdtempSync(join(tmpdir(), "spur-ready-"));
  const started = performance.now();
  const child = spawn(binary, args, { env: { ...env, RUNE_READY_DIR: ready }, stdio: ["ignore", "pipe", "pipe"] });
  const closed = new Promise((done) => child.once("close", done));
  let log = "";
  child.stdout.on("data", (bytes) => (log += bytes));
  child.stderr.on("data", (bytes) => (log += bytes));
  const stop = async () => {
    if (child.exitCode === null && child.signalCode === null) child.kill("SIGTERM");
    await closed;
    rmSync(ready, { recursive: true, force: true });
  };
  try {
    const written = () => readdirSync(ready).find((name) => !name.startsWith("."));
    while (!written()) {
      if (child.exitCode !== null || child.signalCode !== null) throw new Error(`The app exited before ready:\n${log}`);
      if (performance.now() - started > READY_TIMEOUT)
        throw new Error(`No ready signal in ${READY_TIMEOUT} ms:\n${log}`);
      await delay(10);
    }
    return { child, signal: JSON.parse(readFileSync(join(ready, written()), "utf8")), log: () => log, stop };
  } catch (error) {
    await stop();
    throw error;
  }
}
