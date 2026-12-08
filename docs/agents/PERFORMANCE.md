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

## Change the measured scene

When another screen becomes the heaviest, set `scene` in `performance.json` to its heaviest scene. Give `scenario` a new name to prevent comparisons with the old scene. Then set each ceiling from measurements on an idle Mac.

## Binary size

`cargo xtask perf --check` and `cargo xtask smoke` fail when the release binary exceeds `release_binary_mib`. Both `check:push` and `check:ci` run `smoke`. CI runs `cargo xtask bundle`, which fails when the `dist` binary exceeds `dist_binary_mib`.

A required dependency, such as an HTTP client and its TLS stack, can grow the binary past both ceilings. Raising the ceilings for that dependency is an allowed recalibration. Raising them for unintended growth hides a regression. A recalibration must meet all these conditions:

1. Put the dependency and the code that uses it in their own commit.
2. In the next commit, change only the two ceilings. Name the dependency in the message and give both sizes before and after it: `release_binary_mib` from `cargo xtask perf --check`, in `.scratch/performance.json`, and `dist_binary_mib` from `cargo xtask bundle`.
3. Each new ceiling keeps exactly the headroom between the old ceiling and its measurement.
4. The dependency must explain the growth. Any larger increase, or a ceiling change mixed with other changes, is a regression to fix.
