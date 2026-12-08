import assert from "node:assert/strict";
import { readConfig } from "./lib.mjs";
import {
  compare,
  describe,
  incompatibilities,
  isBusy,
  MIN_COMPARE_RUNS,
  REPORT_SCHEMA,
  summarize,
  validateReport,
  verdict,
} from "./perf-report.mjs";

const tolerances = {
  launch_to_ready_ms: { relative: 0.1, absolute: 25 },
  max_resident_mib: { relative: 0.05, absolute: 4 },
  idle_cpu_percent: { relative: 0.1, absolute: 0.25 },
  idle_renders: { relative: 0, absolute: 0.5 },
  release_binary_mib: { relative: 0.02, absolute: 0.25 },
};
const environment = {
  machine: "Mac17,9",
  cpu: "Apple M5 Pro",
  macos: "26.5.1",
  rust: "rustc 1.99.1",
  profile: "release",
  power_source: "AC Power",
  power_mode: "powermode 2",
  scenario: "shell-v1",
};
const sample = (overrides = {}) => ({
  launch_to_ready_ms: 250,
  max_resident_mib: 100,
  idle_cpu_percent: 0.05,
  idle_renders: 0,
  ...overrides,
});
const report = (samples, source = "a", binary = 26.7) => ({
  schema: REPORT_SCHEMA,
  identity: { source_sha256: source },
  environment,
  runs: samples.length,
  samples,
  metrics: { release_binary_mib: binary },
});
const verdicts = (base, head) =>
  Object.fromEntries(compare(base, head, tolerances).metrics.map(({ metric, verdict }) => [metric, verdict]));
const five = (values) => values.map((value) => sample(value));

const baseline = report(
  five([{}, { launch_to_ready_ms: 262 }, { launch_to_ready_ms: 241 }, {}, { launch_to_ready_ms: 1006 }]),
);
assert.deepEqual(compare(baseline, baseline, tolerances).regressions, []);
assert.equal(compare(baseline, baseline, tolerances).same_source, true);

const jitter = report(
  five([
    { launch_to_ready_ms: 270, idle_cpu_percent: 0.2 },
    {},
    { idle_renders: 1 },
    { max_resident_mib: 103 },
    { launch_to_ready_ms: 990 },
  ]),
  "b",
  26.8,
);
assert.deepEqual(compare(baseline, jitter, tolerances).regressions, [], "noise inside floors is not a regression");
const busier = report(five(Array(5).fill({ idle_cpu_percent: 0.25 })), "b");
assert.equal(
  verdicts(baseline, busier).idle_cpu_percent,
  "unchanged",
  "a move outside the relative band but inside the absolute floor is noise",
);
assert.equal(
  verdicts(baseline, report(five(Array(5).fill({ idle_cpu_percent: 0.31 })), "b")).idle_cpu_percent,
  "regressed",
);

const slower = report(
  five(Array(5).fill({ launch_to_ready_ms: 320, idle_cpu_percent: 0.6, idle_renders: 1 })),
  "c",
  28,
);
assert.deepEqual(verdicts(baseline, slower), {
  launch_to_ready_ms: "regressed",
  max_resident_mib: "unchanged",
  idle_cpu_percent: "regressed",
  idle_renders: "regressed",
  release_binary_mib: "regressed",
});
assert.equal(verdicts(slower, baseline).launch_to_ready_ms, "improved");
assert.match(
  describe(compare(baseline, slower, tolerances)),
  /^regressed +launch_to_ready_ms: 250\.00 -> 320\.00 \(\+70\.00, tolerance 25\.00\)$/m,
);
assert.doesNotMatch(describe(compare(baseline, slower, tolerances)), /A\/A/);
assert.match(describe(compare(baseline, baseline, tolerances)), /noise \(A\/A\) comparison/);

const smoke = report([sample()]);
assert.match(incompatibilities(baseline, smoke).join("\n"), new RegExp(`at least ${MIN_COMPARE_RUNS}`));
for (const [key, value] of [
  ["machine", "Mac16,1"],
  ["rust", "rustc 1.100.0"],
  ["power_source", "Battery Power"],
  ["scenario", "different-journey"],
]) {
  const moved = { ...baseline, environment: { ...environment, [key]: value } };
  assert.match(incompatibilities(baseline, moved).join("\n"), new RegExp(key), key);
}
assert.match(incompatibilities(baseline, { ...baseline, schema: 3 }).join("\n"), /schema/);
const unknown = { ...baseline, environment: { ...environment, power_mode: null } };
assert.match(incompatibilities(unknown, unknown).join("\n"), /missing power_mode/);
assert.throws(() => compare(baseline, baseline, {}), /Missing regression tolerances/);
assert.throws(
  () => compare(baseline, baseline, { launch_to_ready_ms: { relative: -1, absolute: 1 } }),
  /Invalid regression tolerance/,
);
assert.throws(() => compare(baseline, report([{}, {}, {}, {}, {}]), tolerances), /invalid launch_to_ready_ms/);

for (const value of [undefined, null, -1, NaN, Infinity, "100"]) {
  const broken = structuredClone(baseline);
  broken.samples[0].max_resident_mib = value;
  broken.metrics.max_resident_mib = 100;
  assert.throws(
    () => compare(baseline, broken, tolerances),
    /invalid max_resident_mib/,
    "summary metrics must never hide a corrupt raw sample",
  );
}
const corruptions = [
  [
    "missing scenario",
    (entry) => {
      delete entry.environment.scenario;
    },
  ],
  [
    "run count",
    (entry) => {
      entry.runs++;
    },
  ],
  [
    "run count",
    (entry) => {
      entry.samples = [];
      entry.runs = 0;
    },
  ],
  [
    "idle_renders",
    (entry) => {
      entry.samples[0].idle_renders = 0.5;
    },
  ],
  [
    "release_binary_mib",
    (entry) => {
      entry.metrics.release_binary_mib = -1;
    },
  ],
];
for (const [message, corrupt] of corruptions) {
  const broken = structuredClone(baseline);
  corrupt(broken);
  assert.throws(() => compare(baseline, broken, tolerances), new RegExp(message));
  assert.throws(() => compare(broken, baseline, tolerances), new RegExp(message));
}
assert.throws(
  () => compare(baseline, baseline, { unknown: { relative: 0, absolute: 0 } }),
  /Unknown comparison metric/,
);
const misleading = structuredClone(baseline);
for (const entry of misleading.samples) entry.release_binary_mib = 1;
assert.equal(
  compare(baseline, misleading, tolerances).metrics.find(({ metric }) => metric === "release_binary_mib").current,
  26.7,
);

const budgets = {
  launch_to_ready_p95_ms: 600,
  max_resident_mib: 128,
  idle_cpu_percent: 1,
  idle_renders: 2,
  release_binary_mib: 26,
};
const launches = (values) =>
  summarize(
    values.map((value) => sample({ launch_to_ready_ms: value })),
    25,
  );
assert.equal(
  launches([250, 262, 241, 250, 687]).launch_to_ready_p95_ms,
  687,
  "with five runs the slowest launch is the 95th percentile",
);
assert.equal(
  launches([...Array(19).fill(250), 687]).launch_to_ready_p95_ms,
  250,
  "twenty runs absorb one stray launch",
);
assert.equal(launches([...Array(18).fill(250), 687, 690]).launch_to_ready_p95_ms, 687, "and no more than one");
assert.equal(
  verdict(launches([250, 250, 250, 250, 250]), budgets, true).status,
  "pass",
  "a pass on a busy Mac is still a pass",
);
assert.equal(verdict(launches([250, 250, 250, 250, 687]), budgets, true).status, "inconclusive");
assert.equal(verdict(launches([250, 250, 250, 250, 687]), budgets, false).status, "fail");
const heavy = { ...launches([250, 250, 250, 250, 687]), max_resident_mib: 200 };
assert.equal(verdict(heavy, budgets, true).status, "fail", "load never excuses memory or size");
assert.deepEqual(verdict(heavy, budgets, true).over, ["launch_to_ready_p95_ms", "max_resident_mib"]);
assert.equal(
  verdict(launches([250]), { ...budgets, idle_renders: undefined }, false).status,
  "fail",
  "a missing ceiling fails",
);
const size = ["release_binary_mib"];
assert.equal(verdict(heavy, budgets, false, size).status, "pass", "a smoke run gates only the ceilings it names");
assert.deepEqual(verdict({ ...heavy, release_binary_mib: 27 }, budgets, false, size).over, size);
assert.equal(isBusy(7.5, 15), false);
assert.equal(isBusy(7.6, 15), true);

assert.deepEqual(validateReport(baseline), baseline);
assert.throws(() => validateReport({ ...baseline, schema: REPORT_SCHEMA + 1 }, "Old"), /Old: not a schema/);

const shipped = readConfig("performance.json");
for (const key of [...Object.keys(budgets), "dist_binary_mib"]) {
  assert(Number.isFinite(shipped[key]) && shipped[key] >= 0, `performance.json needs a number for ${key}`);
}
for (const key of ["scenario", "scene"]) assert.equal(typeof shipped[key], "string", `performance.json needs ${key}`);
assert.doesNotThrow(() => compare(baseline, baseline, shipped.regression_tolerances));
console.log("Performance comparison tests passed");
