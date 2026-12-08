export const REPORT_SCHEMA = 2;
export const MIN_COMPARE_RUNS = 5;
const SAMPLE_METRICS = ["launch_to_ready_ms", "max_resident_mib", "idle_cpu_percent", "idle_renders"];
const nonnegative = (value) => Number.isFinite(value) && value >= 0;
const COMPATIBLE = ["machine", "cpu", "macos", "rust", "profile", "power_source", "power_mode", "scenario"];

const median = (values) => {
  const sorted = [...values].sort((a, b) => a - b);
  const middle = Math.floor(sorted.length / 2);
  return sorted.length % 2 ? sorted[middle] : (sorted[middle - 1] + sorted[middle]) / 2;
};

export const CONFIRM_RUNS = 20;
export const LOAD_SENSITIVE = ["launch_to_ready_p95_ms", "idle_cpu_percent"];
export const isBusy = (loadAverage, cores) => loadAverage > cores / 2;

export function summarize(samples, releaseBinaryMib) {
  const p95 = (metric) =>
    samples.map((sample) => sample[metric]).sort((a, b) => a - b)[Math.ceil(samples.length * 0.95) - 1];
  return {
    launch_to_ready_p95_ms: p95("launch_to_ready_ms"),
    max_resident_mib: p95("max_resident_mib"),
    idle_cpu_percent: p95("idle_cpu_percent"),
    idle_renders: p95("idle_renders"),
    release_binary_mib: releaseBinaryMib,
  };
}

export function verdict(metrics, budgets, busy, ceilings = Object.keys(metrics)) {
  const over = ceilings.filter((metric) => !Number.isFinite(budgets[metric]) || metrics[metric] > budgets[metric]);
  const failures = over.map((metric) => `${metric}: ${metrics[metric]} exceeds ${budgets[metric]}`);
  // why: load slows a launch but never shrinks memory or the binary, so only the time ceilings can be doubted on a busy Mac.
  const doubtful = busy && over.every((metric) => LOAD_SENSITIVE.includes(metric));
  return { status: !over.length ? "pass" : doubtful ? "inconclusive" : "fail", over, failures };
}

export function validateReport(report, label = "Performance report") {
  const invalid = (message) => {
    throw new Error(`${label}: ${message}; record it again.`);
  };
  if (
    report?.schema !== REPORT_SCHEMA ||
    !Array.isArray(report.samples) ||
    !report.environment ||
    typeof report.environment !== "object" ||
    Array.isArray(report.environment)
  ) {
    invalid(`not a schema ${REPORT_SCHEMA} performance report`);
  }
  if (!Number.isSafeInteger(report.runs) || report.runs < 1 || report.runs !== report.samples.length) {
    invalid("run count must match nonempty samples");
  }
  if (typeof report.environment.scenario !== "string" || !report.environment.scenario.trim())
    invalid("missing scenario");
  for (const [index, sample] of report.samples.entries()) {
    for (const metric of SAMPLE_METRICS) {
      if (!nonnegative(sample?.[metric])) invalid(`invalid ${metric} in sample ${index + 1}`);
    }
    if (!Number.isSafeInteger(sample.idle_renders)) invalid(`invalid idle_renders in sample ${index + 1}`);
  }
  if (!nonnegative(report.metrics?.release_binary_mib)) invalid("invalid release_binary_mib");
  return report;
}

export function incompatibilities(base, head) {
  const problems = COMPATIBLE.filter((key) => base.environment[key] !== head.environment[key]).map(
    (key) => `${key}: baseline ${base.environment[key]} vs current ${head.environment[key]}`,
  );
  if (base.schema !== head.schema) problems.push(`schema: ${base.schema} vs ${head.schema}`);
  for (const [name, report] of [
    ["baseline", base],
    ["current", head],
  ]) {
    for (const key of COMPATIBLE) {
      if (report.environment[key] === null || report.environment[key] === undefined || report.environment[key] === "") {
        problems.push(`${name} is missing ${key}; comparable environment data is required`);
      }
    }
    if (report.samples.length < MIN_COMPARE_RUNS) {
      problems.push(`${name} has ${report.samples.length} runs; comparisons need at least ${MIN_COMPARE_RUNS}`);
    }
  }
  return problems;
}

export function compare(base, head, tolerances) {
  validateReport(base, "Baseline");
  validateReport(head, "Current report");
  if (!tolerances || !Object.keys(tolerances).length) throw new Error("Missing regression tolerances");
  const metrics = Object.entries(tolerances).map(([metric, limits]) => {
    if (metric !== "release_binary_mib" && !SAMPLE_METRICS.includes(metric))
      throw new Error(`Unknown comparison metric: ${metric}`);
    const { relative, absolute } = limits ?? {};
    if (![relative, absolute].every(nonnegative)) {
      throw new Error(`Invalid regression tolerance for ${metric}`);
    }
    const value = (report) =>
      metric === "release_binary_mib" ? report.metrics[metric] : median(report.samples.map((sample) => sample[metric]));
    const baseline = value(base);
    const current = value(head);
    const tolerance = Math.max(relative * baseline, absolute);
    if (![baseline, current, tolerance].every(Number.isFinite)) throw new Error(`Cannot compare ${metric}`);
    const delta = current - baseline;
    const verdict = delta > tolerance ? "regressed" : delta < -tolerance ? "improved" : "unchanged";
    return { metric, baseline, current, delta, tolerance, verdict };
  });
  const sameSource =
    typeof base.identity?.source_sha256 === "string" && base.identity.source_sha256 === head.identity?.source_sha256;
  return {
    baseline: base.identity,
    same_source: sameSource,
    metrics,
    regressions: metrics.filter((entry) => entry.verdict === "regressed").map((entry) => entry.metric),
  };
}

export function describe(comparison) {
  const lines = comparison.metrics.map(
    ({ metric, baseline, current, delta, tolerance, verdict }) =>
      `${verdict.padEnd(9)} ${metric}: ${baseline.toFixed(2)} -> ${current.toFixed(2)} (${delta >= 0 ? "+" : ""}${delta.toFixed(2)}, tolerance ${tolerance.toFixed(2)})`,
  );
  if (comparison.same_source) lines.push("Same source fingerprint: this is a noise (A/A) comparison.");
  return lines.join("\n");
}
