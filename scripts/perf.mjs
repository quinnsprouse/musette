import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { cpus, loadavg } from "node:os";
import { join, relative, resolve } from "node:path";
import { attempt, build, launch, options, readConfig, root, withPreferences } from "./lib.mjs";
import {
  CONFIRM_RUNS,
  compare,
  describe,
  incompatibilities,
  isBusy,
  LOAD_SENSITIVE,
  MIN_COMPARE_RUNS,
  REPORT_SCHEMA,
  summarize,
  validateReport,
  verdict,
} from "./perf-report.mjs";

const PROFILE = "release";
const SOURCES = [
  ".cargo",
  "Cargo.lock",
  "Cargo.toml",
  "app.json",
  "assets",
  "crates",
  "rust-toolchain.toml",
  "scripts/lib.mjs",
  "scripts/perf.mjs",
  "scripts/perf-report.mjs",
  "performance.json",
];
const SIZE_CEILINGS = ["release_binary_mib"];
const MAX_ATTEMPTS = 4;
const DRAWN = /^SPUR_DRAWN$/gm;
const REPORTS = join(root, ".scratch/perf");
const LATEST = join(root, ".scratch/performance.json");

const args = options(process.argv.slice(2), {
  flags: ["check", "smoke"],
  values: ["runs", "compare", "save"],
  usage: "cargo xtask perf [--check] [--runs=N] [--save=NAME] [--compare=NAME]",
});
const runs = Number(args.runs ?? MIN_COMPARE_RUNS);
if (!Number.isInteger(runs) || runs < 1 || runs > 100) throw Error("runs must be 1–100");
if (args.save && !/^[a-zA-Z0-9_-]+$/.test(args.save)) throw Error("Invalid baseline name");
const budgets = readConfig("performance.json");
const binary = build(PROFILE, ["rune/tooling"]);
const delay = (ms) => new Promise((done) => setTimeout(done, ms));
const optional = (command, commandArgs) => {
  const result = attempt(command, commandArgs);
  return result.status === 0 ? result.stdout.trim() : null;
};
const cursor = () =>
  optional("osascript", [
    "-l",
    "JavaScript",
    "-e",
    "ObjC.import('AppKit');const p=$.NSEvent.mouseLocation;p.x+','+p.y",
  ]);
const frontmost = () =>
  Number(
    optional("osascript", [
      "-l",
      "JavaScript",
      "-e",
      "ObjC.import('AppKit');$.NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier",
    ]),
  );
const cores = cpus().length;
let maxLoad = loadavg()[0];
if (isBusy(maxLoad, cores))
  console.error(
    `Warning: load average ${maxLoad.toFixed(1)} on ${cores} cores. Measurements need an idle Mac; close busy processes before trusting or chasing these numbers.`,
  );

function files(path) {
  if (!existsSync(path)) return [];
  if (!statSync(path).isDirectory()) return [path];
  return readdirSync(path, { recursive: true })
    .map((name) => join(path, name))
    .filter((file) => statSync(file).isFile());
}

function identity() {
  const hash = createHash("sha256");
  for (const file of SOURCES.flatMap((source) => files(join(root, source))).sort()) {
    hash
      .update(`${relative(root, file)}\0`)
      .update(readFileSync(file))
      .update("\0");
  }
  const status = optional("git", ["status", "--porcelain", "--untracked-files=normal"]);
  return {
    commit: optional("git", ["rev-parse", "--verify", "--quiet", "HEAD"]),
    dirty: status === null ? null : status.length > 0,
    source_sha256: hash.digest("hex"),
    binary_sha256: createHash("sha256").update(readFileSync(binary)).digest("hex"),
  };
}

function environment() {
  const settings = optional("pmset", ["-g"]) ?? "";
  return {
    machine: optional("sysctl", ["-n", "hw.model"]),
    cpu: optional("sysctl", ["-n", "machdep.cpu.brand_string"]),
    macos: optional("sw_vers", ["-productVersion"]),
    rust: optional("rustc", ["--version"]),
    profile: PROFILE,
    power_source: optional("pmset", ["-g", "ps"])?.match(/'([^']+)'/)?.[1] ?? null,
    power_mode: settings.match(/^\s*((?:low)?powermode\s+\d+)/m)?.[1].replace(/\s+/, " ") ?? null,
    scenario: budgets.scenario,
  };
}

const usage = (pid) => {
  const [rss, cpu] = (optional("ps", ["-p", String(pid), "-o", "rss=,%cpu="]) ?? "").split(/\s+/).map(Number);
  if (!Number.isFinite(rss) || !Number.isFinite(cpu)) throw Error("Invalid ps sample");
  return { mib: rss / 1024, cpu };
};
const cpuSeconds = (pid) =>
  (optional("ps", ["-p", String(pid), "-o", "time="]) ?? "")
    .split(":")
    .reduce((total, part) => total * 60 + Number(part), 0);

async function sample() {
  maxLoad = Math.max(maxLoad, loadavg()[0]);
  return withPreferences(async (_, env) => {
    const app = await launch(binary, ["--scene", budgets.scene], { ...env, SPUR_MEASURE: "1" });
    try {
      const launch_to_ready_ms = app.signal.ready_ms;
      if (!Number.isFinite(launch_to_ready_ms)) throw Error("Invalid ready signal");
      // why: a person works at this Mac while it measures. A launch that takes their focus ends the run, so it can't happen once per launch.
      if (frontmost() === app.child.pid) {
        throw Error(
          "The measured app came to the front and took focus from the person at this Mac. Keep the .accessory() launch under SPUR_MEASURE in crates/spur-app/src/main.rs.",
        );
      }
      await delay(5000);
      const drawn = () => app.log().match(DRAWN)?.length ?? 0;
      const before = drawn();
      if (!before) {
        throw Error(
          `The app drew a window but printed no SPUR_DRAWN line, so idle renders cannot be counted. Restore the SPUR_MEASURE output in crates/spur-app/src/main.rs.\n${app.log()}`,
        );
      }
      const pid = app.child.pid;
      const cursorBefore = cursor();
      const cpuBefore = cpuSeconds(pid);
      const idleStart = performance.now();
      const memory = [];
      for (let i = 0; i < 5; i++) {
        memory.push(usage(pid).mib);
        await delay(500);
      }
      return {
        launch_to_ready_ms,
        max_resident_mib: Math.max(...memory),
        idle_cpu_percent: ((cpuSeconds(pid) - cpuBefore) / (performance.now() - idleStart)) * 100000,
        idle_renders: drawn() - before,
        cursor_moved: cursor() !== cursorBefore,
      };
    } finally {
      await app.stop();
    }
  });
}

// why: a person works at this Mac while it measures, so the app opens no more often than the run needs. A smoke run judges only that the app launches and how large it is, so it has no first launch to discard.
if (!args.smoke) {
  console.error("Discarding first launch");
  await sample();
}
// why: moving the cursor over the window redraws it, which measures the person and not the app. Only a sample the cursor could have pushed over a ceiling this run judges is taken again.
const disturbed = (result) =>
  result.cursor_moved &&
  !args.smoke &&
  (result.idle_renders > budgets.idle_renders || result.idle_cpu_percent > budgets.idle_cpu_percent);
async function undisturbed() {
  for (let attempt = 1; ; attempt++) {
    const result = await sample();
    if (!disturbed(result) || attempt === MAX_ATTEMPTS) return result;
    console.error("Cursor moved during the idle interval; measuring again");
  }
}
const samples = [];
async function measure(count) {
  while (samples.length < count) {
    console.error(`Shell journey ${samples.length + 1}/${count}`);
    samples.push(await undisturbed());
  }
}
const judge = () => {
  const metrics = summarize(samples, statSync(binary).size / 1024 / 1024);
  return { metrics, ...verdict(metrics, budgets, isBusy(maxLoad, cores), args.smoke ? SIZE_CEILINGS : undefined) };
};
await measure(runs);
let result = judge();
if (
  args.check &&
  runs < CONFIRM_RUNS &&
  result.over.length &&
  result.over.every((metric) => LOAD_SENSITIVE.includes(metric))
) {
  console.error(`Over a time ceiling after ${runs} runs; confirming with ${CONFIRM_RUNS}`);
  await measure(CONFIRM_RUNS);
  result = judge();
}
const { metrics, failures, status } = result;
const report = {
  schema: REPORT_SCHEMA,
  recorded_at: new Date().toISOString(),
  identity: identity(),
  environment: environment(),
  load: { cores, max_load_average: maxLoad, busy: isBusy(maxLoad, cores) },
  runs: samples.length,
  samples,
  metrics,
  budgets,
  status,
  failures,
};
if (args.compare) {
  const path = args.compare.endsWith(".json") ? resolve(root, args.compare) : join(REPORTS, `${args.compare}.json`);
  const baseline = validateReport(JSON.parse(readFileSync(path, "utf8")), path);
  const problems = incompatibilities(baseline, report);
  if (problems.length) throw Error(problems.join("\n"));
  report.comparison = compare(baseline, report, budgets.regression_tolerances);
}
mkdirSync(REPORTS, { recursive: true });
writeFileSync(LATEST, JSON.stringify(report, null, 2));
if (args.save) writeFileSync(join(REPORTS, `${args.save}.json`), JSON.stringify(report, null, 2));
console.log(JSON.stringify(report, null, 2));
if (report.comparison) console.error(describe(report.comparison));
if (((args.check || args.smoke) && status === "fail") || report.comparison?.regressions.length) process.exitCode = 1;
else if (args.check && status === "inconclusive") {
  process.exitCode = 2;
  console.error(
    `INCONCLUSIVE: ${failures.join("; ")} while the load average reached ${maxLoad.toFixed(1)} on ${cores} cores. A busy Mac slows a launch with no code change, so this is neither a pass nor a regression. Change no code and no ceiling for it: measure again when the Mac is idle, or report these numbers as inconclusive.`,
  );
}
if (process.exitCode === 1 && failures.length)
  console.error(
    `FAIL: ${failures.join("; ")}. Reproduce it, then profile and change one cause; see docs/agents/PERFORMANCE.md. Never raise a ceiling to pass.`,
  );
