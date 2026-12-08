# Guardrails

Clippy's levels are defined once, under `[workspace.lints]` in `Cargo.toml`. Its thresholds and banned calls are in `clippy.toml`. `clippy::all` limits each function to the `too_many_arguments` threshold in `clippy.toml`. The workspace also denies the lints below. `cargo xtask check` fails if this table disagrees with either file.

| Prevents | Lints |
| --- | --- |
| A crash | `indexing_slicing`, `string_slice`, `arithmetic_side_effects`, `unwrap_used`, `expect_used`, `get_unwrap`, `panic`, `unreachable`, `todo`, `unimplemented`, `panic_in_result_fn`, `unwrap_in_result`, `abort` |
| A value silently changed | `cast_possible_truncation`, `cast_possible_wrap`, `cast_sign_loss`, `cast_lossless`, `float_cmp`, `lossy_float_literal`, `trivial_numeric_casts` |
| An error or a case silently dropped | `let_underscore_must_use`, `unused_result_ok`, `map_err_ignore`, `unused_must_use`, `wildcard_enum_match_arm` |
| Code too big to hold in mind | `too_many_lines`, `cognitive_complexity`, `fn_params_excessive_bools`, `struct_excessive_bools`, `needless_pass_by_value` |
| Unsafe code without its proof | `undocumented_unsafe_blocks`, `multiple_unsafe_ops_per_block` |
| Code that says nothing | `unused_qualifications`, `unused_lifetimes` |
| A check that disappears | `debug_assert!`, `debug_assert_eq!`, `debug_assert_ne!`, `allow_attributes` |
| Cleanup that never runs | `mem_forget`, `exit` |
| Debugging code left in | `dbg_macro` |
| State changed for the whole process | `set_var`, `remove_var` |

Fix the problem where the lint reports it.

- Index with `get` or an iterator.
- Do arithmetic with a `checked_` or `saturating_` method, depending on what should happen at the numeric limit.
- Convert with `From` or `try_from`.
- When matching on one of the app's enums, name every variant so that an unhandled new variant fails to compile.
- For a choice, use an enum such as `tokens::Scheme` rather than a second `bool`.
- A `debug_assert!` vanishes in release builds. Handle the case or return an error instead.

Rewriting the code to evade a lint leaves the same risk.

## Source policy

`xtask` parses every Rust file in `crates/*/src`, `crates/*/tests`, and `xtask/tests` with `syn`. It also checks manifests, crate roots, and the whole tree. Each family of rules prevents a different kind of problem.

| Family | Stops |
| --- | --- |
| Theme | Values written in place that miss dark mode, Increase Contrast, and the next theme change |
| Layering | Shared code that depends on screens, and screens that depend on one another, preventing independent replacement |
| Main-thread work | Blocking calls, unbounded queues, and work started from `view` that stall the window or outlive their screen |
| Handlers | Steps inside a handler closure that tests and other callers can't reach |
| Errors and logging | A raw error shown to a person instead of sent to `crate::log` |
| Data | Half-written files, core code that can vary between runs, and lists built in full |
| Escapes | Silenced lints, ignored tests, and tests hidden in source files |
| Text | Comments that drift from the code and files too long to read |
| Tests | Tests that assert nothing or sleep |
| Whole tree | Shared controls nobody sees, handlers the linter can't find, copied bodies, and screens missing required parts |
| Manifests and crate roots | Dependencies, pins, lints, and `unsafe` declared outside their designated place |

`xtask/src/layout/mod.rs` names each of the app's crates, folders, files, and module roles once. Rules build their scopes and messages from that file, as do the test fixtures and the scaffold. `xtask/src/api/app.rs` and `xtask/src/api/rune.rs` hold the app and Rune names that rules match, such as `table_row` and `virtual_rows`. A test fails if the app's examples or pinned Rune lose a name, so a rename can't silence a rule. As tooling, `xtask` follows Clippy and rustfmt, but the app's source policy doesn't apply to its source.

Every rejection prints `path:line: [rule-id] what is wrong and what to do instead` and names a file in this repository to copy. `cargo xtask policy <file>...` runs per-file rules on the named files and reports which files the policy covers. `cargo xtask rules --write` generates the table below from the rules. Folders in the Where column are under `crates/spur-app/src/` unless stated otherwise. Notes below each family's table explain why overlapping rules are needed alongside Clippy or cargo-deny.

<!-- rules:start (generated from the rules in xtask/src by `cargo xtask rules --write`) -->
**Theme**

| Rule | Rejects | Where | Example |
| --- | --- | --- | --- |
| `rune-tokens` | Paths into `rune::tok`, in imports and code | `crates/spur-app/src` except `tokens/`, where the theme is defined | `crates/spur-app/src/ui/controls.rs` |
| `kit-from-tokens` | Any `Kit` constructor, such as `Kit::neutral` or `rune_kit::Kit::from_palette` | `crates/spur-app/src` except `tokens/`, where the theme is defined | `crates/spur-app/src/ui/dialog.rs` |
| `themed-numbers` | Float literals other than `0.0` and `1.0`, and integers other than `0` and `1` that are suffixed `f32` or `f64` or cast to a float. Includes macros such as `vec!`. Excludes a `const` in a file named `metrics.rs` | `crates/spur-app/src` except `tokens/`, where the theme is defined | `crates/spur-app/src/screens/workouts/metrics.rs` |
| `palette-colors` | Authored colors: `Color` paths and literals, `hex("..")` and calls to `rgb`, `rgba`, `srgb`, `oklch` and `oklcha` | `crates/spur-app/src` except `tokens/`, where the theme is defined | `crates/spur-app/src/tokens/palette.rs` |
| `type-scale` | Calls to a `TextStyle` function, which build a text style by hand | `crates/spur-app/src` except `tokens/`, where the theme is defined | `crates/spur-app/src/ui/form.rs` |

**Layering**

| Rule | Rejects | Where | Example |
| --- | --- | --- | --- |
| `shared-imports` | Paths into `screens`, `app` or `spur_core`, through `crate::`, `self::` or `super::`, except the `spur_core::listed!` macro | `ui/` and `recipes/` | `crates/spur-app/src/ui/table.rs`, `crates/spur-app/src/recipes/form.rs` |
| `screen-imports` | Paths into another screen, through `crate::`, `self::` or any number of `super::`, and a field of `.screens` other than the screen's own | `screens/` | `crates/spur-app/src/app/mod.rs`, `crates/spur-app/src/app/preferences.rs` |
| `std-glob` | Glob imports from `std` | every crate's `src/` | `crates/spur-app/src/screens/workouts/service/folder.rs` |

- `std-glob`: Clippy's wildcard_imports would ban every glob. This rule bans only std's, whose names the boundary rules match.

**Main-thread work**

| Rule | Rejects | Where | Example |
| --- | --- | --- | --- |
| `blocking-io` | Paths starting with `std::fs`, `std::net`, `std::process`, `std::thread`, `std::sync::Mutex`, `std::sync::RwLock`, `std::sync::mpsc`, `futures::executor`, `tokio` and `async_std::task::block_on` | `crates/spur-app/src` except a screen's `service` and `store` and the modules under them, which run their blocking calls inside a job | `crates/spur-app/src/screens/workouts/service.rs` |
| `prefs-in-frame` | Paths starting with `rune::prefs` | `crates/spur-app/src` except `app/`, where settings live | `crates/spur-app/src/app/preferences.rs`, `crates/spur-app/src/screens/settings/fields.rs` |
| `unbounded-work` | Paths starting with `async_channel::unbounded`, `std::sync::mpsc::channel` and `std::thread::spawn` | every crate's `src/` | `crates/spur-app/src/screens/workouts/service.rs` |
| `render-work` | Method calls named `request`, `request_opt`, `request_if_changed`, `spawn`, `lock` and `wait` in view code: `view` functions, functions returning `El` or `Sidebar`, or functions they call in the same file. Excludes closures passed to `on_*` methods or to `press`, `press_tx`, `edit`, `picker` or `dialog`, which run on an event | every crate's `src/` | `crates/spur-app/src/screens/workouts/view.rs` |

- `unbounded-work`: Clippy's disallowed_methods could ban these calls but not their imports.

**Handlers**

| Rule | Rejects | Where | Example |
| --- | --- | --- | --- |
| `handler-size` | A handler closure passed to an `on_*` method or to `press`, `press_tx`, `edit`, `picker` or `dialog`, with more than 2 statements in its block | `crates/spur-app/src` | `crates/spur-app/src/screens/workouts/view.rs` |

**Errors and logging**

| Rule | Rejects | Where | Example |
| --- | --- | --- | --- |
| `raw-errors` | `format!`, `format_args!`, `write!` and `writeln!` that interpolate a value named `error`, `err` or `e`, inline or as an argument, unless the macro is itself an argument of `log::event(..)` | `crates/spur-app/src` | `crates/spur-app/src/screens/workouts/words.rs`, `crates/spur-app/src/recipes/remote.rs` |
| `print` | `println!`, `eprintln!`, `print!` and `eprint!`, by name, inside other macros too | `crates/spur-app/src` except `log.rs` and `main.rs`, the diagnostics sink and the protocol source for scripts | `crates/spur-app/src/app/preferences.rs` |

- `print`: Clippy's print_stdout and print_stderr would need exceptions in the two files allowed to print. This rule limits the ban by file and names the sink.

**Data**

| Rule | Rejects | Where | Example |
| --- | --- | --- | --- |
| `atomic-writes` | `fs::write`, called or imported | `crates/spur-app/src` | `crates/spur-app/src/app/preferences.rs` |
| `core-io` | Paths starting with `std::fs`, `std::net`, `std::process`, `std::thread`, `std::env` and `std::time` | `crates/spur-core/src` | `crates/spur-app/src/screens/workouts/service/folder.rs` |
| `core-order` | Paths through `HashMap`, `HashSet`, `hash_map` and `hash_set` | `crates/spur-core/src` | `crates/spur-app/src/app/preferences.rs` |
| `virtual-rows` | `table_row` and `card` outside a closure passed to `table_rows` or `.virtual_rows`, or outside a function in the same file whose every caller is such a closure or such a function | `screens/` and `recipes/` | `crates/spur-app/src/recipes/list.rs`, `crates/spur-app/src/ui/table.rs` |

- `atomic-writes`: Clippy's disallowed_methods could ban fs::write, but it would also apply to xtask, which is tooling.

**Escapes**

| Rule | Rejects | Where | Example |
| --- | --- | --- | --- |
| `lint-escapes` | `#[expect]`, `#[ignore]` and `#![allow]`, also through `cfg_attr` | every crate's `src/` and `crates/*/tests` and `xtask/tests` | `crates/spur-app/tests/app/settings.rs`, `Cargo.toml` |
| `inline-tests` | `#[test]` and `#[cfg(test)]` | every crate's `src/` | `crates/spur-core/tests/zone.rs` |

- `lint-escapes`: Clippy's allow_attributes rejects an outer #[allow] but not an inner #![allow]. No Clippy lint rejects #[expect], or an #[ignore] that gives a reason.

**Text**

| Rule | Rejects | Where | Example |
| --- | --- | --- | --- |
| `comments` | Line comments other than `// why:` and `// SAFETY:`, doc comments and block comments | every crate's `src/` and `crates/*/tests` and `xtask/tests` | `crates/spur-app/src/screens/workouts/service/folder.rs` |
| `file-length` | Files over 300 lines | every crate's `src/` and `crates/*/tests` and `xtask/tests` | `crates/spur-app/src/screens/workouts/view.rs` |

**Tests**

| Rule | Rejects | Where | Example |
| --- | --- | --- | --- |
| `test-asserts` | A `#[test]` with no `assert*` macro and no call to a function or method named `assert*` | `crates/*/tests` and `xtask/tests` | `crates/spur-app/tests/app/workouts/choosing.rs` |
| `test-sleep` | Calls to a function named `sleep` | `crates/*/tests` and `xtask/tests` except a test file named `support.rs`, which holds shared helpers for bounded waits | `crates/spur-app/tests/app/support.rs` |

**Whole tree**

| Rule | Rejects | Where | Example |
| --- | --- | --- | --- |
| `gallery` | A `pub fn` returning `El` with no gallery call through a path into `ui`, such as `ui::avatar`, or an imported name. Excludes `shell` and `title_band`, which draw the window itself | `ui/` and its folders except `ui/gallery/`, the page that shows the shared controls | `crates/spur-app/src/ui/gallery/`, `crates/spur-app/src/ui/gallery/controls.rs`, `crates/spur-app/src/ui/shell.rs` |
| `handler-controls` | A public function or method in `ui/` that takes a handler, a parameter bound by `Fn(&mut S, ..)`, `FnMut` or `FnOnce`, but has no name in this list: `press`, `press_tx`, `edit`, `picker` and `dialog`. Also, a listed name with no such function | `ui/` and its folders except `ui/gallery/`, the page that shows the shared controls | `xtask/src/api/app.rs`, `crates/spur-app/src/ui/mod.rs` |
| `duplicates` | Two functions whose bodies are token-for-token identical and at least 30 tokens long, unless one is a recipe's and the other is a copy outside `recipes/` | every crate's `src/` | `crates/spur-app/src/ui/table.rs` |
| `screen-shape` | A screen folder missing any of `mod.rs`, `view.rs`, `scenes.rs` and `keys.rs`, a line in the `screens!` list, a test file in `crates/spur-app/tests/app` or its `mod` line | `screens/` | `crates/spur-app/src/screens/mod.rs`, `crates/spur-app/src/screens/settings/` |

**Manifests and crate roots**

| Rule | Rejects | Where | Example |
| --- | --- | --- | --- |
| `crate-role` | A folder under `crates/` that the layout map gives no role | `crates/` | `xtask/src/layout/mod.rs` |
| `core-dependencies` | Any dependency, in any section or target table | `crates/spur-core/Cargo.toml` | `crates/spur-app/src/app/ride/workout_file/mod.rs` |
| `path-dependencies` | A path dependency other than the app's on `spur-core` and `spur-platform` | `crates/*/Cargo.toml` except `crates/spur-core/Cargo.toml`, where no dependencies are allowed | `crates/spur-app/Cargo.toml` |
| `workspace-versions` | A dependency without a `path` that does not inherit `.workspace = true` | `crates/*/Cargo.toml` except `crates/spur-core/Cargo.toml`, where no dependencies are allowed | `crates/spur-app/Cargo.toml` |
| `workspace-lints` | A crate without `[lints] workspace = true` | `crates/*/Cargo.toml` and `xtask/Cargo.toml` | `Cargo.toml`, `crates/spur-app/Cargo.toml` |
| `forbid-unsafe` | A crate root without `#![forbid(unsafe_code)]` among its inner attributes: `src/lib.rs`, `src/main.rs`, `src/bin/*.rs`, `src/bin/*/main.rs`, `build.rs`, `tests/*.rs`, `tests/*/main.rs`, `examples/*.rs`, `examples/*/main.rs`, `benches/*.rs` and `benches/*/main.rs`, and any target `path` the manifest names | `crates/*` and `xtask` except `crates/spur-platform`, the one audited boundary for native calls Rune does not expose, where Clippy requires a `SAFETY:` proof on each unsafe block | `crates/spur-platform`, `crates/spur-app/src/lib.rs` |
| `workspace-table` | A `Cargo.toml` without `[workspace.dependencies]` | `Cargo.toml` | `docs/agents/ARCHITECTURE.md` |
| `exact-pins` | A workspace dependency whose version does not start with `=` | `Cargo.toml` | `Cargo.toml` |
| `registry-only` | A workspace dependency with a `path` | `Cargo.toml` | `crates/spur-app/Cargo.toml` |
| `rune-revision` | `rune` or `rune-kit` without a full 40-character `rev` | `Cargo.toml` | `scripts/rune.mjs` |
| `rune-together` | `rune`, `rune-kit` and a crate patched from Rune's repository at different revisions | `Cargo.toml` | `scripts/rune.mjs` |
| `version-match` | Different versions in `app.json` and `[workspace.package]` | `app.json` | `app.json`, `Cargo.toml` |
| `toolchain-match` | A `rust-toolchain.toml` channel that differs from the Rust version in `mise.toml` | `rust-toolchain.toml` | `rust-toolchain.toml`, `mise.toml` |

- `forbid-unsafe`: Cargo can't override one inherited lint for one crate. The attribute replaces a workspace-wide unsafe_code level that would require spur-platform to copy every other lint to opt out.
- `exact-pins`: cargo-deny bans only wildcard versions. This rule requires an exact one.
- `registry-only`: cargo-deny's sources check rejects every Git source but Rune's. It has no rule for paths.
- `rune-revision`: cargo-deny's sources check allows no Git repository except Rune's. It has no revision rule.

<!-- rules:end -->

### What the policy can't see

The rules inspect source code without tracking its effects.

- `blocking-io` checks a blocking call's location, not whether it runs in a job. Each store method takes a `Background` to enforce that requirement ([Reads and writes](ARCHITECTURE.md#reads-and-writes)).
- `syn` doesn't resolve names. In view and row code, the call graph identifies functions by their bare names within one file. `render-work` misses a request in another file's helper unless the helper returns `El` or `Sidebar`. `virtual-rows` rejects a row built by another file's helper.
- Inside a macro, the walker reads comma-separated expressions, as in `vec!`, `format!`, and the rows of `app::gated!`. It reads a body in braces as items. It also reads a `macro_rules!` transcriber as items once its `$` fragments read as plain names. That lets it check the dispatch expanded by `screens!`.
- The walker can't read a macro call in the macro's own syntax, such as `screens! { Workouts => workouts }`. Nor can it read a transcriber that is an expression, as in `app::gated!`, or inserts a visibility, type, or attribute, as in `spur_core::listed!`. Review those by hand.

When changing the policy, prefer a compiler or Clippy rule over a new rule in `xtask`. Prove each rule's accepted and rejected cases in `xtask/tests/`. Fix false positives in the checker instead of adding escapes to the app's code.

## Hooks

The hooks in `.agents/hooks/` run for Claude Code through `.claude/settings.json` and for Codex through `.codex/hooks.json`. `.agents/hooks/wiring.mjs` lists every hook and its timeout. `scripts/test-hooks.mjs` checks both configurations against that list.

- `guard.mjs` runs before each tool call and denies calls that would skip or break the checks:
  - bypassing Git hooks with `--no-verify` or a change to `core.hooksPath`
  - force-pushing
  - capping or silencing lints through `RUSTFLAGS`
  - hand edits under `target/` or `.git/`, or to `Cargo.lock`
  - new Markdown files outside `docs/agents/`, `.agents/skills/`, and `.scratch/`
  - `pkill` and `killall`, which also stop other sessions' builds and checks

  To stop your own process, use its PID with `kill <pid>`.
- `post-edit.mjs` runs after an edit. It blocks on source-policy rejections in edited Rust files. It never waits for a compile. It runs `target/debug/xtask policy` only if the binary is newer than xtask's sources. Otherwise, it says nothing and leaves the rules to `cargo xtask check`. Whole-tree rules run only in `check`.
- `stop.mjs` runs when the agent stops. It blocks once if the UI changed since the last full `look` ([Visual review](TESTING.md#visual-review)). Then it runs `cargo xtask check` and blocks on failure. It skips the run when `cargo xtask check` has already passed on the same tree, which `scripts/checked.mjs` records. It never blocks twice on the same failure.

The hooks see only an agent's tool calls. Shell edits skip `post-edit.mjs`, and `guard.mjs` matches only command text. `cargo xtask check` and CI enforce the checks.

## Git hooks, CI and linters

`cargo xtask setup` points Git at `.githooks/`. `commit-msg` requires a Conventional Commits header of at most 100 characters and rejects a `Co-Authored-By` trailer. `pre-push` blocks a push if the working tree has uncommitted or untracked changes. Otherwise, it runs `cargo xtask check:push`.

CI runs `cargo xtask check:ci`, checks dependencies against the advisory database over the network, then runs `cargo xtask bundle`. When you publish the template, protect the default branch and require CI.

`cargo xtask check` also runs the linters pinned in `mise.toml`: Biome on scripts, hooks, and JSON with `biome.json`, `cargo-deny` on licenses and sources with `deny.toml`, and `actionlint` on the workflow.

## Guide checks

`scripts/docs.mjs` checks the guides: `AGENTS.md`, `README.md`, `docs/agents/` and the skills.

- Each backticked path must exist in this repository or in the pinned Rune. Every name in other backticked spans, such as `ui::table_rows` or `.window_drag()`, must occur as a word in a source file there. Shell commands and lowercase `<placeholder>` names are exempt.
- Each link and `#anchor` must lead to a file and a heading.
- Each Rune README heading cited `under the headings` must exist at the pin.
- The command table in `README.md` must match `xtask/src/main.rs`.

A line starting with `Expected area:` or `Prompt:` names what a trial's agent has yet to write, so the check skips it. Name values by their constants and cite sections by their anchors so the check can detect stale citations.
