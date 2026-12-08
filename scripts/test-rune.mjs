import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { root } from "./lib.mjs";
import { pins, repin } from "./rune.mjs";

const manifest = readFileSync(join(root, "Cargo.toml"), "utf8");
const [core, ...rest] = pins(manifest);
assert.match(core, /^[0-9a-f]{40}$/);
assert.ok(rest.length >= 1, "rune-kit is pinned beside rune");
assert.deepEqual(
  rest,
  rest.map(() => core),
  "rune, rune-kit and the crates patched from Rune share one revision",
);
const moved = repin(manifest, "0".repeat(40));
assert.deepEqual(
  pins(moved),
  [core, ...rest].map(() => "0".repeat(40)),
);
assert.equal(repin(moved, core), manifest, "only the revisions change");
console.log("Rune pin tests passed");
