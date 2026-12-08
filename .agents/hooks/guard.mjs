import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { GUIDE_FOLDERS } from "../../scripts/docs.mjs";
import { root } from "../../scripts/lib.mjs";
import { command as commandOf, editedPaths } from "./paths.mjs";

const input = JSON.parse(readFileSync(0, "utf8"));
const command = commandOf(input);
const paths = editedPaths(input, root);

// why: reading core.hooksPath is harmless; setting, unsetting or overriding it turns the Git hooks off.
function setsHooksPath(part) {
  if (/\s-c\s*core\.hookspath=/i.test(part)) return true;
  const words = (
    part
      .match(/\bgit\b.*?\sconfig\s+(.*)$/)?.[1]
      .trim()
      .split(/\s+/) ?? []
  ).filter((word) => !/^\d*[<>]/.test(word));
  const key = words.findIndex((word) => /^core\.hookspath$/i.test(word));
  if (key < 0) return false;
  return key < words.length - 1 || words.some((word) => /^(?:--unset|--unset-all|unset)$/.test(word));
}

let reason;
const gitCommands = command.split(/[|;&\n]/).filter((part) => /(?:^|\s)git\s/.test(part));
if (
  gitCommands.some(
    (part) =>
      /\bgit\s+(?:commit|merge|rebase|am|push)\b.*(?:\s--no-verify(?:\s|$)|\s-n(?:\s|$))/.test(part) ||
      /\bgit\s+push\b.*\s(?:--force(?:-with-lease|-if-includes)?(?:=\S+)?|-f)(?:\s|$)/.test(part) ||
      setsHooksPath(part),
  )
) {
  reason =
    "Bypassing hooks skips the checks that keep the branch working, and force-pushing can erase others' commits. Run cargo xtask check:push, which .githooks/pre-push also runs, fix what it reports and push normally.";
}
if (/\b(?:RUSTFLAGS|RUSTDOCFLAGS)\s*=.*(?:cap-lints|-A\s*warnings)/.test(command)) {
  reason =
    "Capping or silencing lints hides failures. Fix the diagnostic at its source. Lint levels are set once under [workspace.lints] in Cargo.toml.";
}
if (/(?:^|(?<!\\)[|;&\n(]\s*)(?:sudo\s+)?(?:pkill|killall)\s+\S/.test(command)) {
  reason =
    "pkill and killall also stop builds and checks in other sessions' checkouts. Stop your own process by its PID with kill <pid>, as docs/agents/GUARDRAILS.md#hooks explains.";
}
for (const path of paths) {
  if (/^(?:target\/|\.git\/|Cargo\.lock$)/.test(path)) {
    reason = `${path} is written by Cargo or Git, and a hand edit can corrupt the build or the history. Let the tool change it. For Cargo's files, run cargo update -p <crate> or cargo build, as docs/agents/ARCHITECTURE.md#adding-a-client-crate describes.`;
  }
  if (
    /\.md$/.test(path) &&
    !existsSync(resolve(root, path)) &&
    ![...GUIDE_FOLDERS, ".scratch/"].some((folder) => path.startsWith(folder))
  ) {
    reason =
      "A new Markdown file here becomes an unlisted guide that goes out of date. Put stable guidance in a guide under docs/agents/, such as docs/agents/TESTING.md, and temporary plans or evidence in .scratch/.";
  }
}
if (reason) {
  console.log(
    JSON.stringify({
      hookSpecificOutput: {
        hookEventName: "PreToolUse",
        permissionDecision: "deny",
        permissionDecisionReason: reason,
      },
    }),
  );
}
