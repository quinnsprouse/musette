# Performance

`cargo xtask perf --check` measures a release build against the ceilings in `performance.json`. Run it on an idle Mac.

## What it measures

It launches the scene named by `scene` in `performance.json`. After discarding the first launch, it measures `MIN_COMPARE_RUNS` more, or the number `--runs` requests. A `--scene` launch runs the app's real initialization first, so launch time includes reading preferences and starting the first load.

Each launch sets `SPUR_MEASURE`, and `crates/spur-app/src/main.rs` then starts the app with `.accessory()`. The window opens behind the frontmost window, with no Dock icon, and takes no focus, so a person can keep working at the Mac. A launch that becomes the frontmost app fails the run.

| Ceiling | Measures |
| --- | --- |
| `launch_to_ready_p95_ms` | Process start to Rune's ready signal |
| `max_resident_mib` | Peak resident memory reported by `ps` while idle |
| `idle_cpu_percent` | CPU time while idle, as a share of the idle interval |
| `idle_renders` | Frames drawn or owed while idle, from the `SPUR_DRAWN` lines `crates/spur-app/src/main.rs` prints |
| `release_binary_mib` | The size of the release binary `perf` launches, built with Rune's `tooling` feature because a `--scene` launch needs it |
| `dist_binary_mib` | The stripped `dist` binary's size, which only `cargo xtask bundle` measures |

The first four metrics use the 95th percentile across launches. If the cursor moves during a launch and that sample is over the idle ceilings, the measurement repeats, because a cursor over the window redraws it.

`cargo xtask smoke` launches once. It checks that the app starts and draws, and judges only the binary's size.

A covered window draws nothing. It skips each frame it owes, and `idle_renders` counts those, but a motion that never settles stops while its window is covered. To check for one, keep the measured window in view.

## Read the result

`--check` passes when every metric is within its ceiling, even on a busy Mac, because load only slows the app down.

It exits with code 1 if memory, idle renders, or binary size exceeds a ceiling, or if launch time or idle CPU exceeds one on an idle Mac.

If only launch time or idle CPU exceeds a ceiling and `isBusy` in `scripts/perf-report.mjs` reports a busy Mac, the command prints a line starting `INCONCLUSIVE` and exits with code 2. This is neither a pass nor a regression.

## Compare before and after a change

```sh
cargo xtask perf --runs=10 --save=before
cargo xtask perf --runs=10 --compare=before
```

The comparison fails when a metric worsens by more than its tolerance in `regression_tolerances`. The latest report is `.scratch/performance.json`, and saved baselines are in `.scratch/perf/`.

A busy Mac can double launch time without a code change. Before you investigate a regression, compare against a baseline from the commit before the change, taken on the same Mac. For a real regression, profile the release build with Instruments, change one cause, and measure again.

## The overlay during a ride

The pill is on screen for the hours of a ride, over a film and beside Zwift, so what it costs at rest matters more than how fast it launches. `cargo xtask ride --check` measures it against the `ride` ceilings in `performance.json`.

Each scenario plays one replay with the real panel on screen. It takes no focus, starts no Bluetooth, and reads nothing of Zwift's. After `settle_seconds` it measures for `measure_seconds`.

| Scenario | Replay | The state it holds |
| --- | --- | --- |
| `steady` | `efforts` | The pill in a workout, its countdown falling a second at a time |
| `waiting` | `waiting` | The pill appears at launch, then stays hidden until Zwift opens |

The waiting replay must present a frame while the pill is visible during startup. After it hides, the event loop must keep responding without presenting more frames. The workout replay must keep drawing throughout the measurement.

| Ceiling | Measures |
| --- | --- |
| `cpu_percent` | CPU time as a share of the measured interval |
| `frames_per_second` | Frames presented, from Rune's own count |
| `loop_turns_per_second` | Turns of the event loop: every wake, whether it drew or not |
| `footprint_mib` | What Activity Monitor calls Memory, graphics memory included, from `footprint` |

The app prints the counts once a second under `SPUR_MEASURE_RIDE`, from `crates/spur-app/src/app/ride/overlay/measure.rs`. The report itself costs one loop turn a second, which the ceilings include. Frames and loop turns do not depend on how busy the Mac is, so they are the ceilings to trust and to tighten first. `--scenario=NAME` runs one scenario, and the latest report is `.scratch/ride.json`.

Keep the pointer away from the pill while it measures. With the pointer by the pill the panel listens for it, and the report says so in `pointer_near`; a run over a ceiling with the pointer near is measured again. Measure with the screen unlocked and the display awake: nothing is drawn otherwise, and the command stops with an error when a span has no frame.

### Where the cost comes from

1. **Frames.** A frame costs the same however little changed, because the glass makes Rune draw in step with the system compositor. Count the frames a change draws before anything else. A transition draws at the display's rate until its spring settles, which is two to three times the spring's duration.
2. **Wakes.** `poll` runs on every frame and on every wake. It rests between the wakes it asked for, and `ask_wake` in `crates/spur-app/src/app/ride/overlay/clock.rs` is the one place the ride's wake is asked for. A repeating timer anywhere in the overlay is a regression.
3. **The pointer.** Rune asks where the pointer is 120 times a second for as long as an overlay's input is `OverlayInput::Regions`. `Overlay::listen` sets that only while the pointer is in the pill's `zone` or the pill is held.
4. **Memory.** Almost all of it is graphics memory that Rune holds for the panel. Each transition that blurs keeps a layer afterwards, so a new blur is a memory cost as well as a frame cost.

### Rules for a change to the overlay

- A motion that repeats for as long as a state lasts, such as the waiting ring (`ORBIT_FPS`), needs a frame-rate cap and a reason. One that repeats every second, such as the countdown's roll, is the largest cost the pill has: measure it before and after. `a_roll_in_the_pill_is_still_within_its_frames` in `crates/spur-app/tests/app/ride/roll.rs` counts the frames that roll moves for with no screen, and fails when it would take the steady ride over its ceiling.
- A new source of time goes through `Overlay::wake_in`, so `poll` asks for one wake and rests until it.
- A value that changes without a transition updates its text in place. Replacing a keyed element draws several frames even with no transition.
- After any change to the pill's motion, its sources, or its panel, run `cargo xtask ride --check` and compare with the last `.scratch/ride.json`.

## Change the measured scene

When another screen becomes the heaviest, set `scene` in `performance.json` to its heaviest scene. Give `scenario` a new name to prevent comparisons with the old scene. Then set each ceiling from measurements on an idle Mac.

## Binary size

`cargo xtask perf --check` and `cargo xtask smoke` fail when the release binary exceeds `release_binary_mib`. Both `check:push` and `check:ci` run `smoke`. CI runs `cargo xtask bundle`, which fails when the `dist` binary exceeds `dist_binary_mib`.

The shipped binary is the `dist` profile built without the app's `dev` feature. Its settings were chosen by measurement on this app, and a change to them needs the same measurement:

| Setting | Size of the `dist` binary | Cost | Used |
| --- | --- | --- | --- |
| Thin link-time optimisation | 24.8 MB | None | No |
| Full link-time optimisation | 22.6 MB | A slower build | Yes |
| Full, optimised for size with `s` | 18.8 MB | The interface's own code ran 34 % slower | No |
| Full, optimised for size with `z` | 13.9 MB | It ran 3.4 times slower | No |

Those sizes are with the `dev` feature. Leaving it out, as the bundle does, takes the chosen build from 22.6 MB to 22.1 MB. The speed figures are the CPU time of the headless contrast test, which lays out, animates and paints every scene and story without a GPU. The app draws every second of a ride of hours, so the code that draws is built for speed and never for size.

Code that never runs while the overlay draws is built for size. The `[profile.dist.package.<crate>]` tables in `Cargo.toml` set `opt-level = "z"` for the shader compiler and wgpu, which Rune links but its own Metal backend does not call, the image and media decoders, text editing and spelling, the clipboard, and the workout file parser. These sizes are of the shipped binary, without `dev`:

| Setting | Size of the shipped binary | Cost | Used |
| --- | --- | --- | --- |
| Every crate built for speed | 22.1 MB | None | No |
| The crates in that list built for size | 20.7 MB | None: the contrast test, built with the `dist` profile, took 3.58 s before and 3.52 s after, the median of six runs each | Yes |
| The same, with `panic = "abort"` | 18.0 MB | A panic on a background job ends the app instead of failing that job | Yes |

The shipped app ends on a panic instead of unwinding, which leaves the unwinding tables and landing pads out of the binary. Nothing on the Mac recovers from a panic. The one Rune catches, in `rune-staging`, is wgpu's panic for a lost Vulkan device, and Rune draws on the Mac with its own Metal backend, which reports a lost device as an error. The cost is in the table: a panic in a `crate::jobs::Jobs` worker, which unwinding would turn into a failed job, ends the app. The workspace lints deny `panic`, `unwrap_used`, `expect_used` and `indexing_slicing`, so such a panic would have to come from a dependency. Only `dist` sets it; tests and `cargo run` still unwind.

A crate joins that list only when nothing calls it on a frame, on a wake, or once a second of a ride. Measure the contrast test before and after, built with the `dist` profile, because `cargo xtask perf` and `cargo xtask ride` build `release` and do not see these tables. The tables stay off `release`: without link-time optimisation across crates they made that binary 3 MB larger.

A required dependency, such as an HTTP client and its TLS stack, can grow the binary past both ceilings. Raising the ceilings for that dependency is an allowed recalibration. Raising them for unintended growth hides a regression. A recalibration must meet all these conditions:

1. Put the dependency and the code that uses it in their own commit.
2. In the next commit, change only the two ceilings. Name the dependency in the message and give both sizes before and after it: `release_binary_mib` from `cargo xtask perf --check`, in `.scratch/performance.json`, and `dist_binary_mib` from `cargo xtask bundle`.
3. Each new ceiling keeps exactly the headroom between the old ceiling and its measurement.
4. The dependency must explain the growth. Any larger increase, or a ceiling change mixed with other changes, is a regression to fix.
