import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { pinnedTools, reports } from "./doctor.mjs";
import { readConfig, root } from "./lib.mjs";

const tools = pinnedTools(readFileSync(join(root, "mise.toml"), "utf8"));
const pinned = Object.fromEntries(tools.map(({ name, version }) => [name, version]));
for (const name of ["rust", "node", "biome", "cargo-deny", "actionlint"])
  assert(pinned[name], `mise.toml pins ${name}`);
assert.equal(
  readConfig("biome.json").$schema,
  `https://biomejs.dev/schemas/${pinned.biome}/schema.json`,
  "biome.json's schema names the Biome that mise.toml pins",
);
assert.doesNotMatch(
  readFileSync(join(root, ".github/workflows/ci.yml"), "utf8"),
  new RegExp(tools.map(({ version }) => version.replaceAll(".", "\\.")).join("|")),
  "CI installs tools through mise.toml instead of naming versions",
);

assert.deepEqual(pinnedTools('[tools]\nrust = "1.2.3"\nnode = "4.5.6"\n\n[env]\nX = "1"\n'), [
  { name: "rust", version: "1.2.3" },
  { name: "node", version: "4.5.6" },
]);
assert.equal(reports("rustc 1.99.1 (abc 2026-01-01)", "1.99.1"), true);
assert.equal(reports("v24.20.0", "24.20.0"), true, "node prints a leading v");
assert.equal(reports("Version: 2.6.6", "2.6.6"), true);
assert.equal(reports("rustc 1.99.10", "1.99.1"), false, "versions compare in full");
assert.equal(reports("v24.21.0", "24.20.0"), false, "a different minor is a different tool");
assert.equal(reports("21.99.1", "1.99.1"), false);
console.log("Tool pin tests passed");
