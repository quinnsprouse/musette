import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { options, readConfig, root, run } from "./lib.mjs";

const COMMANDS = { rust: "rustc" };

export function pinnedTools(mise) {
  const section = mise.match(/^\[tools\]\n((?:[^[\n].*\n?|\n)*)/m)?.[1] ?? "";
  return [...section.matchAll(/^([\w-]+) = "([^"]+)"$/gm)].map(([, name, version]) => ({ name, version }));
}

export function reports(output, version) {
  return new RegExp(`(?:^|[^\\w.])v?${version.replaceAll(".", "\\.")}(?:$|[^\\w.])`, "m").test(output);
}

const checks = [];
function check(name, fix, probe) {
  try {
    checks.push({ name, ok: Boolean(probe()), fix });
  } catch (error) {
    checks.push({ name, ok: false, fix, detail: error.message });
  }
}

if (import.meta.filename === process.argv[1]) {
  options(process.argv.slice(2), { usage: "cargo xtask doctor" });
  const minimumMacos = Number(readConfig("app.json").minimum_macos.split(".")[0]);
  check(
    `macOS ${minimumMacos}+`,
    `Use a Mac running macOS ${minimumMacos} or newer.`,
    () => process.platform === "darwin" && Number(run("sw_vers", ["-productVersion"]).split(".")[0]) >= minimumMacos,
  );
  check(
    `Xcode ${minimumMacos}+`,
    `Install Xcode ${minimumMacos}+ and select it with xcode-select.`,
    () => Number(run("xcodebuild", ["-version"]).match(/Xcode (\d+)/)?.[1]) >= minimumMacos,
  );
  for (const { name, version } of pinnedTools(readFileSync(join(root, "mise.toml"), "utf8"))) {
    check(`${name} ${version}`, `Run mise install; mise.toml pins ${name} ${version}.`, () =>
      reports(run(COMMANDS[name] ?? name, ["--version"]), version),
    );
  }
  check("Lockfile", "Run cargo generate-lockfile and commit Cargo.lock.", () => existsSync(join(root, "Cargo.lock")));
  check(
    "Git hooks",
    "Run git init, then cargo xtask setup.",
    () => run("git", ["config", "--get", "core.hooksPath"]) === ".githooks",
  );
  console.log(JSON.stringify({ ok: checks.every((entry) => entry.ok), checks }, null, 2));
  if (checks.some((entry) => !entry.ok)) process.exitCode = 1;
}
