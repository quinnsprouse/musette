import assert from "node:assert/strict";
import { readConfig } from "./lib.mjs";
import { counts, footprintMib, judge, METRICS, overall, rates, scenarios } from "./ride-report.mjs";

const log = [
  "spur: ride: presents=10 redraws=12 turns=300 wakes=120 near=1 drawn=1 clock=8.004",
  "something else the app said",
  "spur: ride: presents=40 redraws=44 turns=900 wakes=360 near=0 drawn=1 clock=28.004",
].join("\n");
const last = {
  presents: 40,
  redraws: 44,
  turns: 900,
  wakes: 360,
  near_seconds: 1,
  drawn: true,
  shown: true,
  clock: 28.004,
};
assert.deepEqual(counts(log), last);
assert.equal(counts("SPUR_DRAWN\n"), null, "a log with no ride line has no counts");
assert.equal(
  counts("x spur: ride: presents=1 redraws=1 turns=1 wakes=1 near=0 drawn=1 clock=1.000"),
  null,
  "the line stands alone",
);
assert.equal(
  counts("spur: ride: presents=1 redraws=1 turns=1 wakes=1 near=0 drawn=1"),
  null,
  "a line that does not say when it was written counts for nothing",
);

const first = { presents: 10, redraws: 12, turns: 300, wakes: 120, near_seconds: 1, clock: 8.004 };
assert.deepEqual(rates(first, last), { frames_per_second: 1.5, loop_turns_per_second: 30 });
assert.throws(() => rates({ ...last, clock: 8.004 }, { ...first, clock: 28.004 }), /backwards/);
assert.throws(() => rates(first, first), /froze or quit/, "an app that stopped reporting has not passed");
assert.throws(
  () => rates(first, { ...last, presents: first.presents }),
  /drew no frame/,
  "a span the screen was locked for has not passed",
);

const peek = "spur: ride: presents=8 redraws=10 turns=90 wakes=8 near=0 drawn=1 clock=1.004";
const hidden = "spur: ride: presents=15 redraws=16 turns=300 wakes=60 near=0 drawn=0 clock=8.004";
const settled = counts([peek, hidden].join("\n"));
const idle = { ...settled, turns: 320, clock: 28.004 };
assert.deepEqual(rates(settled, idle, "waiting"), { frames_per_second: 0, loop_turns_per_second: 1 });
assert.throws(() => rates(counts(hidden), idle, "waiting"), /never appeared/);
assert.throws(() => rates(counts(peek.replace("presents=8", "presents=0")), idle, "waiting"), /never appeared/);
assert.throws(() => rates(settled, { ...idle, drawn: true }, "waiting"), /stay hidden/);
assert.throws(() => rates(settled, { ...idle, presents: 16 }, "waiting"), /stay hidden/);
assert.throws(() => rates(settled, { ...idle, turns: 300 }, "waiting"), /froze or quit/);
assert.throws(() => rates(settled, idle, "efforts"), /drew no frame/);

assert.equal(footprintMib("spur [2555]: 64-bit    Footprint: 171 MB (16384 bytes per page)"), 171);
assert.equal(footprintMib("Footprint: 2048 KB"), 2);
assert.equal(footprintMib("Footprint: 1.5 GB"), 1536);
assert.throws(() => footprintMib("no such process"), /No footprint/);

const ceilings = {
  name: "steady",
  replay: "efforts",
  cpu_percent: 2,
  frames_per_second: 5,
  loop_turns_per_second: 20,
  footprint_mib: 100,
};
const within = { cpu_percent: 1, frames_per_second: 5, loop_turns_per_second: 3, footprint_mib: 90 };
assert.equal(judge(within, ceilings, false).status, "pass", "a metric at its ceiling passes");
const drawing = judge({ ...within, frames_per_second: 66 }, ceilings, true);
assert.equal(drawing.status, "fail", "a busy Mac draws no frames, so frames over the ceiling fail");
assert.match(drawing.failures[0], /steady frames_per_second: 66\.00 exceeds 5/);
assert.equal(judge({ ...within, cpu_percent: 3 }, ceilings, true).status, "inconclusive");
assert.equal(judge({ ...within, cpu_percent: 3 }, ceilings, false).status, "fail");
assert.equal(judge({ ...within, cpu_percent: 3, footprint_mib: 200 }, ceilings, true).status, "fail");
const unmeasured = judge({ ...within, frames_per_second: Number.NaN }, ceilings, false);
assert.equal(unmeasured.status, "fail", "a figure that is not a number has not passed");
assert.match(unmeasured.failures[0], /frames_per_second was not measured/);

assert.equal(overall([{ status: "pass" }, { status: "inconclusive" }]), "inconclusive");
assert.equal(overall([{ status: "inconclusive" }, { status: "fail" }]), "fail");
assert.equal(overall([{ status: "pass" }]), "pass");

const ride = { settle_seconds: 8, measure_seconds: 20, scenarios: [ceilings] };
assert.deepEqual(scenarios({ ride }), [ceilings]);
assert.throws(() => scenarios({}), /settle_seconds/);
assert.throws(() => scenarios({ ride: { ...ride, scenarios: [] } }), /at least one/);
assert.throws(() => scenarios({ ride: { ...ride, scenarios: [{ ...ceilings, replay: "" }] } }), /replay/);
for (const metric of METRICS) {
  const { [metric]: _, ...missing } = ceilings;
  assert.throws(() => scenarios({ ride: { ...ride, scenarios: [missing] } }), new RegExp(metric));
}

// why: the ceilings the command judges by are the ones in the repository.
const committed = scenarios(readConfig("performance.json"));
assert.ok(committed.some((scenario) => scenario.name === "steady"));
assert.ok(committed.some((scenario) => scenario.name === "waiting"));

console.log("Ride measurement tests passed");
