import { spawn } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { cpus, loadavg } from "node:os";
import { join } from "node:path";
import { attempt, build, options, readConfig, root, withPreferences } from "./lib.mjs";
import { isBusy } from "./perf-report.mjs";
import { counts, footprintMib, judge, overall, rates, scenarios } from "./ride-report.mjs";

const LATEST = join(root, ".scratch/ride.json");
const MAX_ATTEMPTS = 3;

const args = options(process.argv.slice(2), {
  flags: ["check"],
  values: ["scenario"],
  usage: "cargo xtask ride [--check] [--scenario=NAME]",
});
const budgets = readConfig("performance.json");
const chosen = scenarios(budgets).filter((scenario) => !args.scenario || scenario.name === args.scenario);
if (!chosen.length) throw new Error(`No ride scenario named ${args.scenario}`);
const { settle_seconds: settle, measure_seconds: span } = budgets.ride;
// why: the same binary `cargo xtask perf` measures, so the two commands share one build.
const binary = build("release", ["rune/tooling"]);
const cores = cpus().length;
let maxLoad = loadavg()[0];
const delay = (seconds) => new Promise((done) => setTimeout(done, seconds * 1000));
const output = (command, commandArgs) => {
  const result = attempt(command, commandArgs);
  if (result.status !== 0) throw new Error(`${command} failed:\n${result.stderr}`);
  return result.stdout;
};
const cpuSeconds = (pid) =>
  output("ps", ["-p", String(pid), "-o", "time="])
    .trim()
    .split(":")
    .reduce((total, part) => total * 60 + Number(part), 0);

// why: a replay puts the real panel on screen, since a headless run draws no overlay and so costs nothing to measure. It starts no Bluetooth and reads nothing of Zwift's.
async function ride(scenario, env) {
  const child = spawn(binary, ["--replay", scenario.replay], {
    env: { ...env, SPUR_MEASURE_RIDE: "1" },
    stdio: ["ignore", "ignore", "pipe"],
  });
  const closed = new Promise((done) => child.once("close", done));
  let log = "";
  child.stderr.on("data", (bytes) => (log += bytes));
  try {
    await delay(settle);
    const before = counts(log);
    if (child.exitCode !== null || !before)
      throw new Error(
        `The replay ${scenario.replay} printed no ride report. Restore it in crates/spur-app/src/app/ride/overlay/measure.rs.\n${log}`,
      );
    const [cpuBefore, started] = [cpuSeconds(child.pid), performance.now()];
    await delay(span);
    const seconds = (performance.now() - started) / 1000;
    const cpu = cpuSeconds(child.pid) - cpuBefore;
    const after = counts(log);
    return {
      cpu_percent: (cpu / seconds) * 100,
      ...rates(before, after, scenario.replay),
      footprint_mib: footprintMib(output("footprint", [String(child.pid)])),
      pointer_near: after.near_seconds > before.near_seconds,
    };
  } finally {
    child.kill("SIGTERM");
    await closed;
  }
}

// why: with the pointer by the pill the panel listens for it, and Rune then asks where it is 120 times a second, which measures the person and not the app; only a run the pointer could have pushed over a ceiling is taken again.
async function undisturbed(scenario) {
  for (let turn = 1; ; turn++) {
    // why: the load is read on both sides of each run and judged for that run alone, so a busy minute earlier in the command does not excuse a later run, and one that turned busy half way is still seen.
    const load = loadavg()[0];
    const metrics = await withPreferences((_, env) => ride(scenario, env));
    const attemptLoad = Math.max(load, loadavg()[0]);
    maxLoad = Math.max(maxLoad, attemptLoad);
    const result = { name: scenario.name, metrics, ...judge(metrics, scenario, isBusy(attemptLoad, cores)) };
    if (result.status === "pass" || !metrics.pointer_near || turn === MAX_ATTEMPTS) return result;
    console.error(`The pointer was by the pill during ${scenario.name}; move it away. Measuring again`);
  }
}

const results = [];
for (const scenario of chosen) {
  console.error(`Ride ${scenario.name}: ${settle} s to settle, ${span} s measured`);
  results.push(await undisturbed(scenario));
}
const status = overall(results);
const report = {
  recorded_at: new Date().toISOString(),
  load: { cores, max_load_average: maxLoad, busy: isBusy(maxLoad, cores) },
  settle_seconds: settle,
  measure_seconds: span,
  results,
  status,
};
mkdirSync(join(root, ".scratch"), { recursive: true });
writeFileSync(LATEST, JSON.stringify(report, null, 2));
console.log(JSON.stringify(report, null, 2));
const failures = results.flatMap((result) => result.failures);
if (args.check && status === "fail") {
  process.exitCode = 1;
  console.error(
    `FAIL: ${failures.join("; ")}. Find what draws or wakes with docs/agents/PERFORMANCE.md. Never raise a ceiling to pass.`,
  );
} else if (args.check && status === "inconclusive") {
  process.exitCode = 2;
  console.error(
    `INCONCLUSIVE: ${failures.join("; ")} while the load average reached ${maxLoad.toFixed(1)} on ${cores} cores. Measure again on an idle Mac.`,
  );
}
