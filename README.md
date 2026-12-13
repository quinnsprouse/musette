# Musette

Musette is a small see-through overlay for indoor bike workouts on Zwift. It sits at the top of the screen or in a bottom corner, over a film on any Space, and shows the current workout block, its target, the time left, and live power, heart rate, and cadence. The pill opens into a bar that shows what comes next. It lives in the menu bar and has no Dock icon.

It needs:

- macOS 26 or later.
- Zwift running on the same Mac. Musette reads Zwift's log and the workout files in `~/Documents/Zwift/Workouts`.
- Bluetooth for direct readings from a trainer or heart-rate strap. Musette joins sensors Zwift has already connected. It can also read live watts from the Zwift workout display.

## Status

Musette is an early release. On its first ride, with Zwift 1.126, it read heart rate, power and cadence over Bluetooth and saw the workout start in Zwift's log. Following a whole workout block by block has not been checked on a real ride yet, and neither have the log lines for a skipped block or a finished workout.

## Install

1. Download Musette.dmg from the [latest release](https://github.com/quinnsprouse/musette/releases/latest). It runs on Apple silicon Macs only.
2. Open the disk image and drag Musette to Applications.
3. Open Musette. It is signed and notarized by Apple, so macOS asks only whether to open an app from the internet.
4. Allow Bluetooth and the Documents folder when macOS asks. Musette needs the first for the sensors and the second for Zwift's log and workouts.

Versions before 0.3.1 had no Developer ID. If you update from one, macOS asks for both permissions once more, because it ties them to the build's signature.

## Try it

```sh
mise install
cargo xtask setup
cargo run -- --replay demo
```

`cargo run -- --replay demo` plays a scripted ride through the overlay, on the real clock. `cargo run` alone starts a live launch, which waits for Zwift. Bluetooth starts only inside the signed app that `cargo xtask bundle` makes. That app is built without the developer's modes: it reads no flag, so `--replay` and `--bench` work only from `cargo run`.

You choose your workout in Zwift. Musette looks for its plan in Zwift's built-in workouts and your local workout folders. It checks again when a missing workout starts and gives late downloads a second chance.

### Synced TrainerRoad workouts

For the full interval chart, put [TrainerRoad for Mac](https://www.trainerroad.com/download) in Applications on the Mac running Musette and Zwift. TrainerRoad can stay closed. Choose the workout in Zwift as usual. If the ride has already started, choose **Reload workout library** in Musette’s menu.

When Zwift names a workout without a matching local plan, Musette looks up that exact variant in the installed TrainerRoad app. A match gives you the full chart and countdown without screen access. Musette reads only the app’s bundled library. It never signs in, reads your TrainerRoad account or saves the library. Custom workouts and newer, changed or ambiguous plans may be unavailable. Check that Musette’s FTP in Settings matches the FTP used for the workout if the targets differ.

### When a plan is unavailable

A synced workout such as a TrainerRoad ride can appear in Zwift without a matching local workout file. Power, cadence and heart rate still work independently. If Zwift or the connected trainer reports a recent ERG command, Musette can show it with the label **ERG**. This is the resistance setting sent to the trainer. It can differ from the prescribed target and expires after 15 seconds.

For the countdown and chart, choose **Read Zwift window for missing intervals and watts…** from Musette’s menu bar icon. Allow Screen Recording if macOS asks and reopen Musette if prompted. Leave the workout display on in Zwift and keep its window open. A movie can cover it.

This option is off by default. Musette reads only Zwift’s game window on your Mac and discards each image after reading it. Choose **Stop reading Zwift window** to turn it off. The pill can show a countdown and target without a full plan. Open it to see the workout name and remaining time when available. The expanded bar reads the workout list at the left of the same Zwift window. It charts up to 15 adjacent blocks and highlights the current one. When the counts agree, the label below the chart gives the range, such as “Blocks 8–22”. If Musette cannot place a block confidently, it leaves out that chart or label and keeps the live readings. A full local plan still takes priority.

Fresh Bluetooth power takes priority, including zero. When it is missing, Musette can use the large live wattage displayed during a workout. A pause can hide that number. Musette leaves power blank if it cannot read a current value. Targets and averages never stand in for live power.

You never type your FTP either. Zwift sets each target as a share of it, so Musette works it out from the targets, from the first one Zwift sets, and keeps it for the next ride. If you type your own in Settings, yours is used until you clear it.

Your maximum heart rate is the one number Zwift keeps to itself: it stays on Zwift's servers and is never written to this Mac. Until you enter yours in Settings, the heart-rate zones use an estimate of 185 beats a minute, and Settings says so.

The window is Settings: FTP, heart-rate zones, and the overlay's options. Open it from the menu-bar menu, or launch Musette again.

## Shortcuts

Every shortcut is Control-Option plus a key, and each has a row in the menu-bar menu.

| Keys | Does |
| --- | --- |
| Control-Option-H | Hide or show the overlay |
| Control-Option-B | Open or close the bar |
| Control-Option-S | Start the workout now |
| Control-Option-N | Next block |
| Control-Option-P | Previous block |
| Control-Option-Right Arrow | Move the clock one second ahead |
| Control-Option-Left Arrow | Move the clock one second back |
| Control-Option-Return | Confirm the countdown is right |

The menu also sets the pill's position and opens Settings (Command-Comma).

Click the pill to open the bar, and click the bar to close it. A bar you open stays open through every block of the workout until you close it. A bar you close stays shut until the block changes. A click does nothing while the pill waits for Zwift. Rest the pointer on the pill for half a second and a line under it says what a click does, with the shortcut that does the same.

While Musette looks for Zwift, the pill shows a ring of marks with one stepping round it. When it finds Zwift, the pill says "Zwift connected" for about two seconds and then shows the numbers. A workout that starts in that time is shown at once.

The pill has five spots: top left, top centre, top right, bottom left and bottom right. Drag the pill or the bar to move it. An outline shows the nearest spot while you hold it, and it settles there when you let go. A fast throw counts toward the spot it is heading for.

## Test bench

```sh
cargo run -- --bench
```

The bench is one ordinary window, "Musette test bench", for watching the overlay ride through a workout. Nothing live starts: no Bluetooth, no Zwift log, no watch for Zwift, no ride journal, no workouts folder, no menu-bar item and no global shortcuts. It needs a debug build; a release build says so and stops. Every ride comes from the same scripted rides as the stories, on a clock the bench controls.

The top of the window is a dark stage with the real overlay at the top, where a ride puts it, hover and motion included. A quiet line at its foot says what is on it: "Workout · pill", "Workout · bar open", "Paused", "Waiting for Zwift" or "Hidden". The stage draws the glass on a dark stand-in, since the system's glass needs a transparent window; to see the real glass panel, run a scripted ride with `cargo run -- --replay <name>`.

A launch plays the block change from three seconds before its first moment. Below the stage, the deck:

| Row | Does |
| --- | --- |
| Timeline | Play or Pause, the time and the length, a track of the workout's blocks with the part ridden brighter and a dot at each moment, and the speed: 1×, 4× or 16×. Click or drag the track to move to that second. The clock stops at the end, and Play there starts over |
| Moments | The workout's moments, from the overlay's stories. Clicking one plays into it at 1× from three seconds before the overlay turns into it. The moment the ride is in is marked |
| Workout | The scripted rides, each with one line on what it shows. Choosing one plays into its first moment |
| Overlay | Open or close the bar (off when the overlay would not offer it), hide or show the overlay, and its position: Left, Centre, Right, Low left or Low right |
| Zwift | Pause or resume as Zwift's menu does, skip to the next block, and make Zwift quit or start again |
| Sensors | Mute or unmute power, heart rate or cadence; Target off plan sends a trainer target 100 W above the plan's |
| Motion | Slow every motion of the overlay to 1×, ½×, ¼× or ⅒× (the ride's clock keeps its speed). Tune shows steppers for the glass's springs for opening, closing and changing in place, and the content fade; Back to the defaults; Copy these values puts them on the clipboard as lines for `tokens/overlay/morph.rs`; Loop the bar opens and closes the bar every two seconds until stopped |

A muted number stays muted and a hidden overlay stays hidden when you move on the timeline.

| Key | Does |
| --- | --- |
| Space | Play or pause |
| Left Arrow, Right Arrow | Step one second back or ahead; with Shift, ten |
| B | Open or close the bar |
| H | Hide or show the overlay |

The bench is also the `Overlay/Test bench` story in the Playground. To watch a motion frame by frame, `cargo xtask motion` records each `Overlay/Motion/…` story as a filmstrip in `.scratch/motion/`, and `--slow` records every frame at twice the size. In the Playground, R replays a motion story.

## Built on Spur

Musette is built on Spur, a starter kit for macOS desktop apps in Rust and [Rune](https://github.com/anomalyco/rune), made for coding agents. It keeps Spur's crates, checks, and hooks: edit, render every state with `cargo xtask look`, then run `cargo xtask check` ([one loop](AGENTS.md#one-loop)). [Architecture](docs/agents/ARCHITECTURE.md) describes the code.

## Commands

| Command | Purpose |
| --- | --- |
| `cargo xtask doctor` | Check the Mac, Xcode, and the tools pinned in `mise.toml` |
| `cargo xtask setup` | Point Git at the hooks in `.githooks/` |
| `cargo xtask new screen <name>` | Create and register a screen and its test module |
| `cargo xtask look [--scene NAME]` | Render every scene and story in light and dark at both sizes, and report findings |
| `cargo xtask motion [--story NAME] [--slow]` | Record each overlay motion story as a filmstrip in `.scratch/motion/` |
| `cargo xtask check` | Run formatting, linter, policy, Clippy, test, and guide checks |
| `cargo xtask smoke` | Check that a release launch draws and that the release binary is within its size ceiling |
| `cargo xtask check:push` | What the pre-push hook runs: `check`, then `smoke` |
| `cargo xtask check:ci` | `check` and `smoke` on [a fresh copy](docs/agents/TESTING.md#a-fresh-copy) of the staged files |
| `cargo xtask perf --check` | Check release launch, memory, idle cost, and binary size against `performance.json` |
| `cargo xtask ride --check` | Check what the overlay costs during a ride: CPU, frames, wakes, and memory against `performance.json` |
| `cargo xtask native` | Check a real window. It takes over the pointer and keyboard while it runs |
| `cargo xtask bundle` | Build a signed local `.app`, a zip, and a disk image |
| `cargo xtask policy <file>...` | Apply the per-file source rules to the named files |
| `cargo xtask rules [--write]` | Print the rule table, or rewrite it in [Guardrails](docs/agents/GUARDRAILS.md#source-policy) |
| `cargo xtask rune <revision>` | Move the Rune pin, then run `check`, `look`, and a performance comparison |

Start with [AGENTS.md](AGENTS.md). Read [Shipping](docs/agents/SHIPPING.md) before you distribute the app. [MIT](LICENSE). Third-party assets and dependencies keep their own licenses.
