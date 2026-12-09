// why: the app prints one of these a second under SPUR_MEASURE_RIDE (crates/spur-app/src/app/ride/overlay/measure.rs); the counts are totals since launch, and the clock is the app's own, in seconds.
const RIDE_LINE = /^spur: ride: presents=(\d+) redraws=(\d+) turns=(\d+) wakes=(\d+) near=([01]) clock=(\d+\.\d+)$/gm;
const UNITS = { B: 1 / 1024 / 1024, KB: 1 / 1024, MB: 1, GB: 1024 };

export const METRICS = ["cpu_percent", "frames_per_second", "loop_turns_per_second", "footprint_mib"];
// why: a busy Mac takes CPU time from the app and never draws a frame or wakes the loop for it.
export const LOAD_SENSITIVE = ["cpu_percent"];

export function counts(log) {
  const lines = [...log.matchAll(RIDE_LINE)];
  const last = lines.at(-1);
  if (!last) return null;
  const [presents, redraws, turns, wakes] = last.slice(1, 5).map(Number);
  // why: the seconds so far in which the panel listened for the pointer.
  const near_seconds = lines.filter((line) => line[5] === "1").length;
  return { presents, redraws, turns, wakes, near_seconds, clock: Number(last[6]) };
}

// why: the counts are divided by the app's own clock between the two reports, since the script reads them up to a second after the app wrote them. An app that stopped reporting has frozen, and a frozen app would otherwise pass as one that draws nothing. Every scenario holds a state that draws, so a span with no frame was measured with the screen locked or the display asleep, and it would pass under every ceiling.
export function rates(before, after) {
  const seconds = after.clock - before.clock;
  if (!(seconds > 0)) throw new Error("The app printed no new ride report during the measured span; it froze or quit");
  if (after.presents < before.presents || after.turns < before.turns)
    throw new Error("The ride report's counts went backwards");
  if (after.presents === before.presents)
    throw new Error(
      "The app drew no frame during the measured span; unlock the screen, wake the display and measure again",
    );
  return {
    frames_per_second: (after.presents - before.presents) / seconds,
    loop_turns_per_second: (after.turns - before.turns) / seconds,
  };
}

// why: `footprint` reports what Activity Monitor calls Memory, graphics memory included, which `ps` leaves out.
export function footprintMib(text) {
  const [, amount, unit] = text.match(/Footprint:\s+([\d.]+)\s+(B|KB|MB|GB)\b/) ?? [];
  const mib = Number(amount) * UNITS[unit];
  if (!Number.isFinite(mib)) throw new Error("No footprint in the output of footprint");
  return mib;
}

export function scenarios(budgets) {
  const ride = budgets?.ride;
  const positive = (value) => Number.isFinite(value) && value > 0;
  if (!ride || !positive(ride.settle_seconds) || !positive(ride.measure_seconds))
    throw new Error("performance.json needs ride.settle_seconds and ride.measure_seconds");
  if (!Array.isArray(ride.scenarios) || !ride.scenarios.length)
    throw new Error("performance.json needs at least one ride scenario");
  for (const scenario of ride.scenarios) {
    if (!/^[a-z-]+$/.test(scenario.name ?? "") || !/^[a-z-]+$/.test(scenario.replay ?? ""))
      throw new Error("A ride scenario needs a name and the replay it plays");
    for (const metric of METRICS) {
      if (!Number.isFinite(scenario[metric]) || scenario[metric] < 0)
        throw new Error(`Ride scenario ${scenario.name} needs a ceiling for ${metric}`);
    }
  }
  return ride.scenarios;
}

export function judge(metrics, ceilings, busy) {
  // why: a figure that is not a number was never measured, and what was never measured has not passed.
  const over = METRICS.filter((metric) => !(metrics[metric] <= ceilings[metric]));
  const failures = over.map((metric) =>
    Number.isFinite(metrics[metric])
      ? `${ceilings.name} ${metric}: ${metrics[metric].toFixed(2)} exceeds ${ceilings[metric]}`
      : `${ceilings.name} ${metric} was not measured`,
  );
  const doubtful = busy && over.length > 0 && over.every((metric) => LOAD_SENSITIVE.includes(metric));
  return { status: !over.length ? "pass" : doubtful ? "inconclusive" : "fail", over, failures };
}

export function overall(results) {
  const statuses = results.map((result) => result.status);
  if (statuses.includes("fail")) return "fail";
  return statuses.includes("inconclusive") ? "inconclusive" : "pass";
}
