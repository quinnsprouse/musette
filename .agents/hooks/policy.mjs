import { existsSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { attempt, binaryPath } from "../../scripts/lib.mjs";
import { POLICY_TIMEOUT } from "./wiring.mjs";

function newest(path) {
  if (!existsSync(path)) return 0;
  const stat = statSync(path);
  if (!stat.isDirectory()) return stat.mtimeMs;
  return Math.max(0, ...readdirSync(path).map((name) => newest(join(path, name))));
}

// why: building xtask takes seconds to minutes, so feedback after an edit uses the binary `cargo xtask` last built if it is current, or says nothing. Cargo.lock isn't counted: when it changes for another crate, Cargo leaves this binary as it is, so the binary would look stale until xtask's own sources changed.
export function freshXtask(root, target) {
  const binary = binaryPath("xtask", "dev", root, target);
  if (!existsSync(binary)) return undefined;
  const sources = Math.max(...["xtask/src", "xtask/Cargo.toml"].map((path) => newest(join(root, path))));
  return statSync(binary).mtimeMs >= sources ? binary : undefined;
}

// why: xtask policy picks the files its rules cover, so the hook passes every edited Rust file.
export function policyRejections(root, paths, binary) {
  const files = paths.filter((path) => path.endsWith(".rs") && existsSync(join(root, path)));
  if (!binary || !files.length) return "";
  const result = attempt(binary, ["policy", ...files], { cwd: root, timeout: POLICY_TIMEOUT });
  if (result.error || result.status === 0) return "";
  return `${result.stdout}${result.stderr}`.trim();
}
