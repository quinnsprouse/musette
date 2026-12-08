import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { attempt, checked, recordChecked, root, run, treeFingerprint } from "../../scripts/lib.mjs";
import { fingerprint, stampedFingerprint, VISUAL_PATHS, visualReviewNeeded } from "../../scripts/look.mjs";
import { CHECK_TIMEOUT } from "./wiring.mjs";

const input = JSON.parse(readFileSync(0, "utf8"));
const inGit = existsSync(resolve(root, ".git"));
const uiChanged = inGit && run("git", ["status", "--porcelain=v1", "--", ...VISUAL_PATHS]) !== "";
if (
  visualReviewNeeded({
    uiChanged,
    stampCurrent: stampedFingerprint() === fingerprint(),
    hookActive: input.stop_hook_active === true,
  })
) {
  console.log(
    JSON.stringify({
      decision: "block",
      reason:
        "The UI changed since the last visual review, and tests can't judge how it looks. Run cargo xtask look and read the PNGs and findings, as docs/agents/TESTING.md#visual-review describes.",
    }),
  );
  process.exit(0);
}

if (inGit && run("git", ["status", "--porcelain=v1"])) {
  const tree = treeFingerprint();
  // why: cargo xtask check records its own pass, so a tree the agent already checked isn't checked again here.
  const previous = checked();
  if (previous.fingerprint !== tree || !previous.ok) {
    if (input.stop_hook_active && previous.fingerprint === tree) {
      console.log(
        JSON.stringify({
          systemMessage:
            "Checks still fail on this unchanged tree. Run cargo xtask check, fix what it reports and edit again; docs/agents/GUARDRAILS.md lists what each check enforces.",
        }),
      );
    } else {
      const result = attempt("cargo", ["xtask", "check"], { timeout: CHECK_TIMEOUT });
      if (result.error?.code === "ETIMEDOUT") {
        console.log(
          JSON.stringify({
            decision: "block",
            reason: `cargo xtask check timed out after ${CHECK_TIMEOUT / 1000} seconds, often due to a cold build. The work is unverified. Run it to completion and fix any failure, as AGENTS.md#one-loop describes. A pass is remembered, so stopping after it runs no second check.`,
          }),
        );
      } else {
        const ok = result.status === 0;
        recordChecked(tree, ok);
        if (!ok)
          console.log(
            JSON.stringify({
              decision: "block",
              reason: `Checks failed, so the work is incomplete. Fix each failure below and rerun cargo xtask check, as AGENTS.md#one-loop requires:\n${`${result.error ?? ""}\n${result.stdout}\n${result.stderr}`.slice(-5000)}`,
            }),
          );
      }
    }
  }
}
