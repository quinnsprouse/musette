import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { options, run, targetDir } from "./lib.mjs";

options(process.argv.slice(2), { usage: "cargo xtask check:ci" });
const directory = mkdtempSync(join(tmpdir(), "spur-template-"));
const built = targetDir();
// why: the copy builds apart from this checkout so neither serves the other's artifacts. Locally an APFS clone of target/ keeps the dependencies built here at no disk cost; a CI runner has nothing to clone, so there the copy builds under target/, which the workflow caches.
const cached = Boolean(process.env.CI);
const target = cached ? join(built, "fresh-copy") : join(directory, "target");
const env = { ...process.env, CARGO_TARGET_DIR: target };
delete env.GIT_INDEX_FILE;
delete env.GIT_DIR;
delete env.GIT_WORK_TREE;
const copyRun = (command, args) => run(command, args, { cwd: directory, env, stdio: "inherit", timeout: undefined });
const original = run("git", ["status", "--porcelain=v1", "--untracked-files=all"]);
try {
  run("git", ["checkout-index", "--all", "--prefix", `${directory}/`]);
  assert(existsSync(join(directory, "Cargo.lock")), "Stage the template, including Cargo.lock, before testing it.");
  assert(!existsSync(join(directory, ".git")));
  if (!cached) {
    mkdirSync(target);
    for (const profile of ["debug", "release"]) {
      if (existsSync(join(built, profile))) run("cp", ["-cR", join(built, profile), join(target, profile)]);
    }
  }
  copyRun("git", ["init", "--quiet", "--initial-branch=main"]);
  copyRun("node", ["scripts/setup.mjs"]);
  assert.equal(
    run("git", ["config", "--get", "core.hooksPath"], { cwd: directory, env }),
    ".githooks",
    "setup points Git at the hooks",
  );
  copyRun("cargo", ["xtask", "check"]);
  copyRun("cargo", ["xtask", "smoke"]);
  const identity = JSON.parse(readFileSync(join(directory, "app.json"), "utf8"));
  identity.name = "Trail";
  identity.identifier = "dev.example.trail";
  writeFileSync(join(directory, "app.json"), `${JSON.stringify(identity, null, 2)}\n`);
  copyRun("cargo", ["xtask", "new", "screen", "template_probe"]);
  copyRun("cargo", ["xtask", "check"]);
  rmSync(directory, { recursive: true, force: true });
} catch (error) {
  // why: the cloned build output is gigabytes and proves nothing; the copied source is the evidence.
  if (!cached) rmSync(target, { recursive: true, force: true });
  console.error(`Template failure evidence retained at ${directory}`);
  throw error;
}
assert.equal(
  run("git", ["status", "--porcelain=v1", "--untracked-files=all"]),
  original,
  "Testing the fresh copy changed this checkout",
);
console.log(
  "Fresh staged template passes checks and the release journey, accepts a new identity, scaffolds a screen that passes checks, and leaves the original checkout as it was.",
);
