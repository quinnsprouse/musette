import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import { attempt, build, options, readConfig, root, withPreferences } from "./lib.mjs";

export const OVERLAP = /chrome: .* overlaps the traffic lights/;
const THEMES = ["light", "dark"];
const OUT = join(root, ".scratch/look");
const STAMP = join(OUT, "stamp.json");
// why: a flag the binary stops answering opens a window instead, which would run until the default timeout.
const LIST_TIMEOUT = 30_000;
// why: stories drawn in one appearance whatever the Mac's; the test bench is always dark, so its two renders match by design.
const ONE_APPEARANCE = new Set(["Overlay/Test bench"]);
// why: the window is dark in both appearances, as its board draws it, so a scene is drawn once; only the Playground's stories follow the appearance.
const SCENE_THEMES = ["dark"];
export const VISUAL_PATHS = [
  "app.json",
  "crates/spur-app/build.rs",
  "crates/spur-app/src",
  "crates/spur-core/src",
  "assets/fonts",
  "assets/icons",
  "Cargo.lock",
];

export function fingerprint() {
  const hash = createHash("sha256");
  const walk = (path) => {
    if (!statSync(path).isDirectory()) {
      hash.update(relative(root, path)).update(readFileSync(path));
      return;
    }
    for (const name of readdirSync(path).sort()) walk(join(path, name));
  };
  for (const path of VISUAL_PATHS) walk(join(root, path));
  return hash.digest("hex");
}

export function stampedFingerprint() {
  return existsSync(STAMP) ? JSON.parse(readFileSync(STAMP, "utf8")).fingerprint : undefined;
}

export function slug(path) {
  return path
    .toLowerCase()
    .replace(/[^\p{Alphabetic}\p{N}]+/gu, "-")
    .replace(/^-+|-+$/g, "");
}

export function visualReviewNeeded({ uiChanged, stampCurrent, hookActive }) {
  return uiChanged && !stampCurrent && !hookActive;
}

function list(binary, flag) {
  const listed = attempt(binary, [flag], { timeout: LIST_TIMEOUT });
  if (listed.error?.code === "ETIMEDOUT") {
    throw Error(
      `${flag} printed no list in ${LIST_TIMEOUT / 1000} s, so the app ignored it; crates/spur-app/src/main.rs answers --list-stories, --list-sizes and --list-story-sizes, and Rune --list-scenes.`,
    );
  }
  if (listed.status !== 0) throw Error(`${flag} failed: ${listed.stderr}`);
  const names = listed.stdout
    .split("\n")
    .map((line) => line.trim())
    .filter(Boolean);
  if (!names.length) throw Error(`${flag} listed nothing`);
  return names;
}

// why: the playground follows the app's appearance setting, not --theme, so each theme gets its own preferences.
function prefer(folder, theme) {
  const dir = join(folder, readConfig("app.json").identifier);
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, "prefs.json"), JSON.stringify({ appearance: theme }));
}

function snap(binary, env, name, size, theme, args) {
  const png = join(OUT, `${name}.png`);
  const flags = ["--snap", png, "--tree", join(OUT, `${name}.json`), "--theme", theme, "--size", size];
  const result = attempt(binary, [...flags, "--scale", "1", "--frames", "120", "--at", "2", ...args], { env });
  const log = result.stdout + result.stderr;
  writeFileSync(join(OUT, `${name}.log`), log);
  if (result.status !== 0) throw Error(`${name} failed:\n${log}`);
  console.log(png);
  return { png, finding: log.match(OVERLAP)?.[0] };
}

async function render(binary, jobs) {
  const findings = [];
  for (const { name: target, args, sizes, themes } of jobs) {
    for (const size of list(binary, sizes)) {
      const shots = [];
      for (const theme of themes) {
        const name = `${slug(target)}-${theme}-${size}`;
        const shot = await withPreferences((folder, env) => {
          prefer(folder, theme);
          return snap(binary, env, name, size, theme, args);
        });
        if (shot.finding) findings.push(`${name}: ${shot.finding}`);
        shots.push(readFileSync(shot.png));
      }
      if (shots.length > 1 && !ONE_APPEARANCE.has(target) && shots[0].equals(shots[1])) {
        throw Error(
          `${target} at ${size} renders the same in light and dark, so the app ignored the appearance look gave it. Make look's prefs.json match what crates/spur-app/src/app/preferences.rs reads.`,
        );
      }
    }
  }
  return findings;
}

async function main() {
  const { scene: requested } = options(process.argv.slice(2), {
    values: ["scene"],
    usage: "cargo xtask look [--scene NAME]",
  });
  const binary = build("dev");
  const jobs = [
    ...list(binary, "--list-scenes").map((name) => ({
      name,
      args: ["--chrome", "--scene", name],
      sizes: "--list-sizes",
      themes: SCENE_THEMES,
    })),
    ...list(binary, "--list-stories").map((name) => ({
      name,
      args: ["--playground", name],
      sizes: "--list-story-sizes",
      themes: THEMES,
    })),
  ];
  const chosen = requested ? jobs.filter((job) => job.name === requested) : jobs;
  if (!chosen.length) {
    throw Error(`Unknown scene or story ${requested}. Choose one of: ${jobs.map((job) => job.name).join(", ")}`);
  }
  if (!requested) rmSync(OUT, { recursive: true, force: true });
  mkdirSync(OUT, { recursive: true });
  const findings = await render(binary, chosen);
  if (findings.length) throw Error(`Findings:\n${findings.join("\n")}`);
  if (!requested) writeFileSync(STAMP, JSON.stringify({ fingerprint: fingerprint() }));
  console.log("No findings. Read the PNGs: tests cannot judge how the interface looks.");
}

if (import.meta.filename === process.argv[1]) await main();
