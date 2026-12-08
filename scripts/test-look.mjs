import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { root, runeSource } from "./lib.mjs";
import { OVERLAP, slug, VISUAL_PATHS, visualReviewNeeded } from "./look.mjs";

assert.equal(visualReviewNeeded({ uiChanged: true, stampCurrent: false, hookActive: false }), true);
assert.equal(visualReviewNeeded({ uiChanged: true, stampCurrent: true, hookActive: false }), false);
assert.equal(
  visualReviewNeeded({ uiChanged: false, stampCurrent: false, hookActive: false }),
  false,
  "a fresh copy has no stamp",
);
assert.equal(
  visualReviewNeeded({ uiChanged: true, stampCurrent: false, hookActive: true }),
  false,
  "never loop on the stop hook",
);

assert.equal(slug("workouts/no-results"), "workouts-no-results", "scene names become file names");
assert.equal(slug("Design/Tokens"), "design-tokens");
assert.equal(slug("Recipes/Popup menu"), "recipes-popup-menu");
assert.equal(slug("Café/Menü 2"), "café-menü-2", "Rune keeps letters outside ASCII");
assert.equal(slug("--Lists/ Many--"), "lists-many");

for (const path of ["app.json", "crates/spur-app/build.rs", "assets/fonts", "Cargo.lock", "crates/spur-core/src"]) {
  assert(VISUAL_PATHS.includes(path), `${path} can change a picture, so it needs a look`);
}
for (const path of VISUAL_PATHS) assert(existsSync(join(root, path)), `${path} is gone; update VISUAL_PATHS`);

const rune = join(runeSource(), "crates/rune/src");
assert(
  readdirSync(rune, { recursive: true })
    .filter((name) => name.endsWith(".rs"))
    .some((name) => OVERLAP.test(readFileSync(join(rune, name), "utf8"))),
  `the pinned Rune no longer prints the traffic-light overlap OVERLAP in scripts/look.mjs matches, so look would miss it; match Rune's new wording (${rune})`,
);
console.log("Look tests passed");
