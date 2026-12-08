// Remembers a passing `cargo xtask check` for the tree it ran on, so the stop hook doesn't run the check again.
// With no argument it prints the tree's fingerprint. Given the fingerprint from before the check, it records the
// pass if the tree is still that one.

import { existsSync } from "node:fs";
import { join } from "node:path";
import { options, recordChecked, root, treeFingerprint } from "./lib.mjs";

const usage = "node scripts/checked.mjs [fingerprint]";
const {
  positional: [before],
} = options(process.argv.slice(2), { positional: 1, usage });
// why: check:ci runs in a copy that is no Git repository, and nothing stops there.
if (existsSync(join(root, ".git"))) {
  const now = treeFingerprint();
  if (before === undefined) console.log(now);
  else if (before === now) recordChecked(now, true);
}
