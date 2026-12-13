# Testing

`cargo xtask check` runs every test in this guide except the [native probe](#native-probe), which runs only when the person agrees. Test files follow the [source rules](GUARDRAILS.md#source-policy) too.

## The app's test binary

`crates/spur-app/tests/app/main.rs` is one test binary with a module per area. `support.rs` creates its runtimes through `spur::app(storage).headless_runtime(..)` ([Headless tests](RUNE.md#headless-tests)).

| Module | Proves |
| --- | --- |
| `shell.rs` | Each screen keeps the shell's regions, and nothing escapes the header |
| `audit.rs` | Scenes leave no work pending, and every control has a name, a key, and an effect |
| `contrast.rs` | All drawn text, icons, graphics, and accent edges are readable |
| `theme.rs` | `rune_kit` controls and every dialog take their colors from the theme |
| `actions.rs` | Each action runs by chord and by menu and does nothing when its scope or a modal forbids it |
| `screens.rs` | Supplies each screen's `Rows` for the generic tests, with no tests of its own |
| `probe.rs` | `ProbeKeys` and `performance.json` name scenes and keys the app has |
| `recipes.rs` | Each story's controls work, and each recipe does what it shows |
| `layout.rs` | Settings lines up with the shell |
| `settings.rs` | Settings is the whole window, preferences apply and persist, and the Open at login switch shows what a fake of macOS's login items answers |
| `storage.rs` | Files go in the storage folder, and memory storage writes none |
| `workouts/` | The workouts read with no screen: Zwift's folder and the workouts Zwift ships, as the overlay is offered them |
| `crates/spur-core/tests/` | Zones, workouts, the ride and the sensor and log decoders |
| `xtask/tests/` | Every rule's accepted and rejected cases, plus the scaffold |

`contrast.rs` requires 4.5:1 for text and 3:1 for other inks against the drawn background. It tests at rest and with one control of each kind hovered and pressed. There are four exceptions:

- Ink at zero opacity is invisible, such as a row's pin before hover.
- Ink that is fainter than at the sample before is fading out, such as a countdown's old digit while it leaves. The test measures it where it comes to rest.
- WCAG sets no requirement for the disabled role.
- On a `pressed` fill in light mode, `faint` graphics at 2.80:1 and `muted` text at 4.40:1 are the two known gaps in [Design tokens](DESIGN-TOKENS.md). Both await a palette decision.

The test treats a fill as a background unless it has the `ui::GRAPHIC` role, as a status dot does. It measures only borders drawn in the accent role, such as focus or selection edges. It can't measure focus that no scene shows. Stories are measured as drawn, with Increase Contrast off ([Known gaps](RUNE.md#known-gaps-and-how-spur-handles-them)).

## When you replace the home screen

Settings, in `screens/settings/` and `tests/app/settings.rs`, is the home screen and the only one. A screen that replaces it follows these steps.

1. Run `cargo xtask new screen <name>`. Move its line to the top of `screens!` in `screens/mod.rs` to make it `Route::HOME`.
2. The scaffold puts a back button in the new screen's title band. On the home screen, the button leads to the same screen and does nothing, so `audit.rs` fails. Remove it, as `screens/settings/view.rs` builds a band with tabs and no back control, or put `ui::sidebar_toggle` there. Remove the button from the screen's test.
3. Show the update state on the home screen, as `screens/settings/update.rs` does with a card and `screens/settings/view.rs` with a chip in the band. Nothing else in the window shows an available update.
4. Give the screen a `Rows` in `SCREENS` in `tests/app/screens.rs` once it has actions, a modal, or quiet controls. Without that entry, a screen with actions fails `actions.rs`.
5. `audit.rs` checks a table's selected row wherever a scene or a story shows one. No scene does today, so the kit's table story keeps that check alive; a screen with a table needs a scene that selects a row.
6. In `scripts/native-probe.swift`, set `ProbeKeys` to the scene, keys, and menu titles of the screen to measure ([Native probe](#native-probe)). The probe moves focus with Tab and clicks a tab in the title band. Add a table's or a text field's steps when the measured screen has one.
7. In `performance.json`, set `scene` to your screen's heaviest scene and `scenario` to a new name, then measure the new ceilings ([Performance](PERFORMANCE.md)). `probe.rs` fails until steps 6 and 7 name scenes and keys that the app has.
8. Run `cargo xtask check`. It names each place that still cites the old screen:
   - A rule whose `example` or `shows` was the old screen's file fails `xtask/tests/rules/table.rs`. In the rule's definition under `xtask/src/`, name a file of yours instead, then run `cargo xtask rules --write`.
   - `scripts/docs.mjs` fails on each guide that cites a file or name that is gone.

   The check can't see scene and render names, such as `settings/zones` and `settings-zones`. Search `AGENTS.md`, `README.md`, `docs` and `.agents` for the old screen's name, then update each mention.
9. Remove the old screen's domain from `spur-core` and its tests from `crates/spur-core/tests/` once nothing uses them. Keep `listed.rs`, which `screens!` uses.

## Writing tests

- A scene is a state to look at. `look`, `audit.rs`, `contrast.rs`, `theme.rs`, and the header test in `shell.rs` cover every scene in every screen's `SCENES`, including new scenes.
- A journey proves behavior across steps. Write one `#[test]` per thing a person does and name it for what they see. Put it in `tests/app/<screen>.rs` or, once there are several journeys, a file per journey under `tests/app/<screen>/`. Drive the app through keys, the pointer, and accessibility actions, as a person would. Assert on both the state and the tree.
- A recipe test opens its story with `rt.open_playground` and proves that the pattern works, so you can copy a working recipe. Put a new recipe's test in `tests/app/recipes.rs`.
- An action needs no test of its own. `actions.rs` runs each action from its screen's first scene and compares the screen's `snapshot` before and after. If an action can't act there, such as Undo with nothing to undo, add a line to the screen's `arrange`. If the screen has a modal, provide `modal`, which every action must respect.
- The audit clicks one control of each kind in every scene. Keys that differ only by a trailing number belong to one kind. If a control's effect doesn't show in the tree, put it in the screen's `quiet` in `tests/app/screens.rs`. Such a control requests the current state or has an effect outside the app.

## Helpers in `support.rs`

Tests wait through the helpers in `crates/spur-app/tests/app/support.rs` and never sleep (`test-sleep`). Read the file for the full set. The names alone don't explain these differences:

- `launch(storage, size)` runs the real app on that storage, then settles. `runtime(scene, dark, size)` starts from a scene on memory storage without settling. `start(route)` in `screens.rs` opens a screen's first scene and settles.
- `settle` runs frames until nothing animates and no screen `is_busy`. If the app hasn't settled after `MAX_FRAMES` frames, it fails the test. It waits only for the app's screens. To wait for a story's own work, use `wait_until` around `rt.frame`, as `tests/app/recipes/remote.rs` does.
- `wait_until` returns whether its condition became true within its bound. It doesn't fail by itself, so assert on its return value or the resulting state.
- `click` presses the pointer at the element's center, reaching whatever is drawn on top there. `act` runs an accessibility click on the element itself.
- `type_into` sets a field's whole value through an accessibility action without settling.
- `choose` picks a `ui::picker` option by its position, because the picker's item ids are positions.
- `Folder::new(name)` creates its own temporary folder and removes it on drop.

## Storage tests

- Use a `Folder` and its `storage()`. Never use `Storage::open`, which opens your own Application Support folder.
- To test a relaunch, make two `launch` calls on one folder's storage, dropping the first runtime between them, as in `settings.rs`.
- Write a damaged file with `folder.write`. To make a save fail, make the folder read-only with `fs::set_permissions`, as `settings.rs` does. To give the workouts' reader a folder, build the storage with `Storage::with_workouts`, as `tests/app/workouts/mod.rs` does; a test never reads the real Documents folder.
- When a test runs the real binary, set `RUNE_PREFS_DIR` to a `Folder`, as `settings.rs` does.

## Synced Zwift workouts

To check a locally installed TrainerRoad library without starting a ride, run `cargo run -p spur --example trainerroad_workout -- "Ericsson +2" 190 2451`. The numbers are a test FTP in watts and elapsed workout seconds. The expected point is block 16 of 32 at 76 W with 129 seconds left in the block. A final optional argument specifies the folder containing TrainerRoad.app.

Run `cargo test -p spur --test app workouts::trainerroad` to build a synthetic Mac library and check the entire read, including the variant, indoor selection, corrupt inputs and Zwift overrides. Run `cargo test -p spur --test app ride::follow` for the late offer, skip, pause and manual reload. Run `cargo test -p spur-core --test trainerroad` for fractional boundaries, ramps, whole-watt targets and rejected plans.

Run `cargo test -p spur --test app synced` for a mid-ride launch with an empty library. The fixture exercises the real log reader, sensor state, permission denial, retries, a late plan, stale replies and the rendered pill. Run `cargo test -p spur-core --test zwift_hud` to check how the parser tells the interval timer and live watts apart from elapsed time, the target and averages.

The six Playground stories under `Overlay/Synced` work with no game, recording permission or trainer. Render one with `cargo xtask look --scene "Overlay/Synced/Live watts"`. The active pill should show 0:18, 178 live watts and a 171 W target. The paused pill should show 1:08 and an 86 W target. The Bar story shows the name and time remaining with no readable list. In the Workout profile story, block 16 of 32 is the ninth bar in the visible range of 8–22. Look for 2:09, 90 live watts, 76 target watts and 49:10 remaining. Run `cargo test -p spur-core --test zwift_profile` for repeated targets, missing rows, ambiguous highlights and inconsistent star counts.

To run a private screenshot through Vision and the parser, use `cargo run -p spur --example zwift_frame -- path/to/zwift.png` from the repository root. Pass additional paths for more frames. Use the game window at its native aspect ratio. The example prints only interpreted interval fields. Keep rider screenshots and logs out of Git.

## Visual review

`cargo xtask look` renders every scene that `--list-scenes` prints and every story that `--list-stories` prints. It renders each in light and dark at the sizes from `--list-sizes`: `tokens::WINDOW` and `tokens::MIN_WINDOW`. Each render writes `<slug>-<theme>-<size>.png` to `.scratch/look/`, along with its tree in a `.json` file and its log. Scenes render with `--chrome`, which paints the traffic lights and a cyan box around them where AppKit puts them. The box marks the space to keep clear. It is only in the render, so a theme can't change it. Any element over the traffic lights is a finding. Stories render only their stage.

To render one scene or story, pass `--scene NAME`. Only a full run stamps its result. The stop hook blocks if a file under `VISUAL_PATHS` in `scripts/look.mjs` has uncommitted changes absent from the last full run.

There are no pixel goldens, because they would break whenever the demo is replaced. Read the PNGs.

## Native probe

Give your terminal Accessibility permission before running `cargo xtask native`. The command builds the app, launches the scene named by `ProbeKeys`, and runs `scripts/native-probe.swift` against the real window. The probe finds everything by element key. It checks the menu bar, traffic lights, drag regions, and accessibility notifications. It moves focus with Tab and clicks a tab in the title band. It types into no text field, so text editing, dead keys, and copy and paste are checked by hand. It takes over the pointer and keyboard while it runs, posting input only while the app is frontmost. Its log is `.scratch/native/probe.log`.

`ProbeKeys`, at the top of the probe, holds the scene, keys, and menu titles it depends on. Update them in the same change that renames any of them or replaces the measured screen. `tests/app/probe.rs` fails `check` until they match the app.

## A fresh copy

`cargo xtask check:ci` copies the Git index, not the working tree, into a temporary folder. Stage every file you mean to keep, including `Cargo.lock`. It runs `scripts/setup.mjs`, `check`, and `smoke` in that copy. Then it gives the app a new name and identifier, scaffolds a screen with `cargo xtask new screen`, and runs `check` again. A failure absent from your checkout's `check` comes from an unstaged file, a path or tool only your machine has, or something that breaks with a new identity or screen. The copy stays at the printed path after a failure.

`check:ci` measures no timings. A busy machine adds timing noise, so only `cargo xtask perf --check` enforces launch time and idle cost limits.

## What stays manual

Real VoiceOver speech and CJK input method composition need manual checks. Judging how the interface looks requires reading the PNGs.
