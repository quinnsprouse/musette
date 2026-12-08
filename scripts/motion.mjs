import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { attempt, build, options, readConfig, root, withPreferences } from "./lib.mjs";
import { slug } from "./look.mjs";

const OUT = join(root, ".scratch/motion");
// why: a window wide enough that the playground's stage holds the whole 1240-point overlay panel; the crop is where the stage draws it.
const SIZE = "1800x900";
const CROP = "248,370,1240,92";
const FPS = 60;
// why: each change is recorded from just before it for this long, enough for the slowest spring in the table to settle; every third frame is one tile.
const LEAD_S = 0.05;
const FRAMES = 54;
const EVERY = 3;
const LIST_TIMEOUT = 30_000;

function stories(binary) {
  const listed = attempt(binary, ["--list-motion"], { timeout: LIST_TIMEOUT });
  if (listed.status !== 0) throw Error(`--list-motion failed: ${listed.stderr}`);
  return listed.stdout
    .split("\n")
    .map((line) => line.trim())
    .filter(Boolean)
    .map((line) => {
      const [name, times] = line.split("\t");
      return { name, times: times.split(",").map(Number) };
    });
}

function record(binary, env, story, at, index, slow) {
  const name = `${slug(story)}-${index + 1}${slow ? "-slow" : ""}`;
  const png = join(OUT, `${name}.png`);
  const every = slow ? 1 : EVERY;
  const args = [
    "--playground",
    story,
    "--size",
    SIZE,
    "--scale",
    slow ? "2" : "1",
    "--theme",
    "dark",
    "--fps",
    `${FPS}`,
    "--frames",
    `${FRAMES}`,
    "--start",
    `${Math.max(0, at - LEAD_S)}`,
    "--strip",
    png,
    "--every",
    `${every}`,
    "--cols",
    "1",
    "--crop",
    CROP,
  ];
  const result = attempt(binary, args, { env });
  if (result.status !== 0) throw Error(`${name} failed:\n${result.stdout}${result.stderr}`);
  console.log(png);
  return `${name}.png\t${story}, change ${index + 1} at ${at} s, every ${every === 1 ? "" : `${every}th `}frame at ${FPS} fps from ${LEAD_S} s before it`;
}

async function main() {
  const { story: chosen, slow } = options(process.argv.slice(2), {
    flags: ["slow"],
    values: ["story"],
    usage: "cargo xtask motion [--story NAME] [--slow]",
  });
  const binary = build("dev");
  const all = stories(binary);
  const picked = chosen ? all.filter((story) => story.name === chosen) : all;
  if (!picked.length)
    throw Error(`Unknown motion story ${chosen}. Choose one of: ${all.map((s) => s.name).join(", ")}`);
  if (!chosen) rmSync(OUT, { recursive: true, force: true });
  mkdirSync(OUT, { recursive: true });
  const index = await withPreferences((folder, env) => {
    const dir = join(folder, readConfig("app.json").identifier);
    mkdirSync(dir, { recursive: true });
    writeFileSync(join(dir, "prefs.json"), JSON.stringify({ appearance: "dark" }));
    return picked.flatMap((story) => story.times.map((at, n) => record(binary, env, story.name, at, n, slow)));
  });
  writeFileSync(join(OUT, chosen ? `${slug(chosen)}.txt` : "index.txt"), `${index.join("\n")}\n`);
  console.log("Read every strip: top to bottom is time. The index names what each one shows.");
}

if (import.meta.filename === process.argv[1]) await main();
