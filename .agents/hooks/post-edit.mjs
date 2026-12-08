import { readFileSync } from "node:fs";
import { root } from "../../scripts/lib.mjs";
import { editedPaths } from "./paths.mjs";
import { freshXtask, policyRejections } from "./policy.mjs";

const input = JSON.parse(readFileSync(0, "utf8"));
const rejections = policyRejections(root, editedPaths(input, root), freshXtask(root));
if (rejections) {
  console.log(
    JSON.stringify({
      decision: "block",
      reason: `Source policy rejects this edit. Fix each line below now, because cargo xtask check fails on the same rules. Each line names its [rule], which docs/agents/GUARDRAILS.md lists with an example.\n${rejections.slice(-3000)}`,
    }),
  );
}
