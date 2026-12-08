import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { options, root, run, runeSource } from "./lib.mjs";

// why: rune, rune-kit and each crate patched from Rune's repository carry the same revision, and all of them move together.
const PIN = /( = \{ git = "https:\/\/github\.com\/anomalyco\/rune", rev = ")([0-9a-f]{40})(")/g;
const manifest = join(root, "Cargo.toml");

export function pins(text) {
  return [...text.matchAll(PIN)].map((match) => match[2]);
}

export function repin(text, revision) {
  return text.replace(PIN, `$1${revision}$3`);
}

function step(title, command, args) {
  console.error(`\n== ${title}: ${command} ${args.join(" ")}`);
  run(command, args, { stdio: "inherit", timeout: 1_800_000 });
}

let repinned = false;

function bump(revision, usage) {
  if (!/^[0-9a-f]{40}$/.test(revision ?? "")) throw new Error(`Usage: ${usage}`);
  const before = readFileSync(manifest, "utf8");
  const [current, ...rest] = pins(before);
  if (!current || rest.some((pin) => pin !== current)) {
    throw new Error("Cargo.toml must pin rune, rune-kit and each crate patched from Rune to one revision.");
  }
  if (current === revision) throw new Error(`Rune is already pinned to ${revision}.`);
  if (run("git", ["status", "--porcelain", "--", "Cargo.toml", "Cargo.lock"])) {
    throw new Error("Commit or restore Cargo.toml and Cargo.lock first, so the bump is its own change.");
  }
  const baseline = `rune-${current.slice(0, 7)}`;
  const database = dirname(runeSource()).replace("/checkouts/", "/db/");
  step("Measure the current pin", "cargo", ["xtask", "perf", "--runs=10", `--save=${baseline}`]);
  writeFileSync(manifest, repin(before, revision));
  repinned = true;
  step("Resolve the new pin", "cargo", ["update", "-p", "rune", "-p", "rune-kit"]);
  const changes = run("git", ["-C", database, "diff", current, revision, "--", "CHANGELOG.md"]);
  const notes = join(root, ".scratch/rune", `${current.slice(0, 7)}-${revision.slice(0, 7)}.diff`);
  mkdirSync(dirname(notes), { recursive: true });
  writeFileSync(notes, changes);
  console.error(`\nRune's changelog between the pins is in ${notes}. Read it before trusting a green run.`);
  step("Check the code and the guides", "cargo", ["xtask", "check"]);
  step("Render every scene", "cargo", ["xtask", "look"]);
  step("Compare performance", "cargo", ["xtask", "perf", "--runs=10", `--compare=${baseline}`]);
  console.log(
    `Rune moved from ${current.slice(0, 7)} to ${revision.slice(0, 7)} and every step passed. Before committing: read ${notes}, read the PNGs, and reread docs/agents/RUNE.md against the new source, removing each known gap Rune has closed along with its workaround.`,
  );
}

if (import.meta.filename === process.argv[1]) {
  try {
    const usage = "cargo xtask rune <full 40-character revision>";
    bump(options(process.argv.slice(2), { positional: 1, usage }).positional[0], usage);
  } catch (error) {
    const left = repinned
      ? "\nCargo.toml keeps the new pin: fix the failing step and run the rest by hand, or restore Cargo.toml and Cargo.lock to go back."
      : "";
    console.error(`${error.message}${left}`);
    process.exitCode = 1;
  }
}
