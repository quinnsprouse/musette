import { existsSync } from "node:fs";
import { join } from "node:path";
import { options, root, run } from "./lib.mjs";

options(process.argv.slice(2), { usage: "cargo xtask setup" });

if (existsSync(join(root, ".git"))) {
  run("git", ["config", "--local", "core.hooksPath", ".githooks"]);
  console.log("Git hooks installed from .githooks");
} else {
  console.log("Git hooks skipped. Run git init, then cargo xtask setup.");
}
