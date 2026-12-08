import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { anchors, commandProblems, guides, missing, references, sourceNames, unresolved } from "./docs.mjs";
import { root } from "./lib.mjs";

const guide = [
  "Read `crates/spur-app/src/lib.rs`, `src/main.rs`, `scripts/native-probe.swift` and [Rune](RUNE.md), not `screens/<name>/view.rs` or `.scratch/look/a.md`.",
  "- `crates/rune/README.md`, under the headings Playground; Text fields.",
  "See `ui/gone.rs`, `scripts/gone.swift`, [a guide](GONE.md#part) and [elsewhere](https://example.com/a.md).",
  "Expected area: `ui/future.rs`, [later](FUTURE.md).",
  "Good: `ui/future.rs`.",
].join("\n");
assert.deepEqual(references(guide).code, [
  "crates/spur-app/src/lib.rs",
  "src/main.rs",
  "scripts/native-probe.swift",
  "crates/rune/README.md",
  "ui/gone.rs",
  "scripts/gone.swift",
  "ui/future.rs",
]);
assert.deepEqual(references(guide).links, ["RUNE.md", "GONE.md#part"]);
assert.deepEqual(references(guide).headings, [{ file: "crates/rune/README.md", names: ["Playground", "Text fields"] }]);

const scratch = mkdtempSync(join(tmpdir(), "spur-docs-"));
const put = (path, text) => {
  mkdirSync(dirname(join(scratch, path)), { recursive: true });
  writeFileSync(join(scratch, path), text);
};
try {
  put("rune/crates/rune/README.md", "# Rune\n\n## The `Playground`\n\nText fields are below.\n");
  put("rune/crates/rune/src/prefs.rs", 'const DIR: &str = "RUNE_PREFS_DIR";\n');
  put("repo/src/lib.rs", "pub mod ui;\npub const MAX_WORKOUTS: usize = 1;\nimpl Rows { pub fn checked_add() {} }\n");
  put("repo/src/ui/mod.rs", 'pub fn table_rows() {}\nconst VIEW: &str = "screens/view.rs";\n');
  put("repo/.githooks/commit-msg", "HOOKED\n");
  put("repo/notes.md", "MAX_NOTED\n");
  put("repo/target/debug/out.rs", "pub const MAX_BUILT: usize = 1;\n");
  const words = sourceNames([join(scratch, "repo"), join(scratch, "rune")]);
  assert(words.has("HOOKED"), "a Git hook is source, though it has no extension");
  const problems = missing("docs/agents/EXAMPLE.md", guide, join(scratch, "rune"), words);
  assert.equal(problems.length, 5, problems.join("\n"));
  for (const target of ["`ui/gone.rs`", "`scripts/gone.swift`", "GONE.md", "“Text fields”", "`ui/future.rs`"]) {
    assert(
      problems.some((problem) => problem.startsWith("docs/agents/EXAMPLE.md: ") && problem.includes(target)),
      target,
    );
  }
  assert(problems.filter((problem) => problem.includes("ui/future.rs")).length === 1, "only the line outside the area");

  const cited = [
    "`MAX_WORKOUTS`, `ui::MAX_WORKOUTS`, `RUNE_PREFS_DIR`, `MAX_WORKOUTS + 1`, `ui::table_rows()`, `impl Rows`, `checked_`.",
    "Run `xcrun stapler staple <app>`, then open `ui/<your screen>.rs`.",
    "Prompt: `Add a Widgets screen that lists every widget.`",
    "Tested at `eec5b72` and `7ead7d6`.",
    "`MAX_WORKOUT`, `MAX_NOTED`, `MAX_BUILT`, `ui::MAX_GONE`, `close_dialog()`, `ui::gone::table_rows`, `stale_`.",
    "`impl Gone`, `Rows<Absent>`, `ui::MAX_GONE` again.",
  ].join("\n");
  const unknown = missing("docs/agents/EXAMPLE.md", cited, join(scratch, "rune"), words);
  assert.deepEqual(
    unknown.map((problem) => problem.match(/`(\w+)`/)[1]),
    ["MAX_WORKOUT", "MAX_NOTED", "MAX_BUILT", "MAX_GONE", "close_dialog", "gone", "stale_", "Gone", "Absent"],
    "a shell command, a placeholder, a prompt and a revision pass; a missing name fails once, wherever it sits in the span",
  );
} finally {
  rmSync(scratch, { recursive: true, force: true });
}

const headings =
  "# Guide\n\n## Binary size\n\n```sh\n# not a heading\n```\n\n## Helpers in `support.rs`\n\n## Notes\n\n## Notes\n";
assert.deepEqual([...anchors(headings)], ["guide", "binary-size", "helpers-in-supportrs", "notes", "notes-1"]);
const sections = [
  "[here](#binary-size), [there](RUNE.md#latest), [hooks](GUARDRAILS.md#hooks).",
  "[gone](#binary-sizes), [stale](RUNE.md#latests), [elsewhere](GUARDRAILS.md#hook).",
].join("\n");
const broken = missing("docs/agents/EXAMPLE.md", `${headings}\n${sections}`, root, new Set(["support", "rs"]));
assert.deepEqual(
  broken.map((problem) => problem.match(/link to (\S+) is broken/)?.[1]),
  ["#binary-sizes", "RUNE.md#latests", "GUARDRAILS.md#hook"],
  broken.join("\n"),
);
assert.equal(unresolved("docs/agents/TESTING.md#visual-review"), "");
assert.equal(unresolved("AGENTS.md#one-loop"), "");
assert.match(unresolved("docs/agents/TESTING.md#visual-reviews"), /no heading for #visual-reviews/);
assert.match(unresolved("docs/agents/GONE.md#hooks"), /leads nowhere/);
for (const file of ["AGENTS.md", "docs/agents/TESTING.md", ".agents/skills/spur-screen/SKILL.md"]) {
  assert(guides().includes(file), file);
}

const main =
  'const HELP: &str =\n    "cargo xtask <look|check:ci>\ncargo xtask new screen <name>\ncargo xtask rules [--write]";';
const table = (...commands) => commands.map((command) => `| \`cargo xtask ${command}\` | Purpose |`).join("\n");
assert.deepEqual(commandProblems(table("look", "check:ci", "new screen <name>", "rules [--write]"), main), []);
assert.deepEqual(commandProblems(table("look --scene NAME", "check:ci", "new screen <name>", "rules"), main), []);
assert.deepEqual(
  commandProblems(table("look", "check", "new screen <name>", "perf:compare"), main).map(
    (problem) => problem.match(/`cargo xtask ([^`]+)`/)[1],
  ),
  ["check:ci", "rules", "check", "perf:compare"],
  "a command the table leaves out, and one main.rs lacks",
);
assert.equal(commandProblems(table("look"), "fn main() {}").length, 1, "no HELP to compare with");
console.log("Guide reference tests passed");
