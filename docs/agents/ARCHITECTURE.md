# Architecture

| Crate | Owns | May depend on |
| --- | --- | --- |
| `spur-core` | Deterministic domain types: zones, workouts, the ride, sensor bytes, Zwift's log lines, and time as text | Nothing |
| `spur-platform` | Native calls Rune does not expose and any unsafe code: file watches, Bluetooth, the menu-bar item, the panel, and the login item | AppKit, Core Bluetooth, ServiceManagement |
| `spur-app` | The app's frame, screens, the overlay, recipes, shared controls, and tokens | Rune, serde, both crates above |

### Core modules

Each takes times as plain numbers and reads no file, clock, or environment.

| Module | Holds |
| --- | --- |
| `zone` | `Ftp`, power zones, heart-rate zones from a maximum, a threshold, or custom floors, and `FtpLearner`, which works the FTP out from the targets Zwift sets |
| `workout` | `Workout` and its blocks, and `Plan`, which is no workout, a timed one, or one Musette can only show numbers for |
| `ride` | `Ride`, the state machine. `Ride::apply` takes an `Event` and `Ride::snapshot` gives the `Snapshot` the pill draws |
| `sensor` | Decoders for the Bluetooth heart-rate, power, speed and cadence, and indoor-bike packets, and `CadenceMeter` |
| `zwift_log` | `LogClock`, which turns the log's stamps into absolute seconds, and `classify`, which picks the lines that matter |
| `zwift_hud` | Reads the current interval from positioned text in a Zwift workout display. The countdown and target must be unambiguous. Only the large central number can supply live watts. The sidebar supplies a bounded run of adjacent blocks around the highlighted row. Only matching counts can supply a position |
| `zwift_wad` | Reads the packed archive Zwift ships its own workouts in: `unpack` checks and unpacks it, and `entries` walks the files inside. The format is version 11, as Zwift 1.126 writes it; any other version is refused |
| `clock_text` | Countdowns, clock times, and watts as text |

### Platform modules

Everything here runs on the main thread and reports through callbacks.

| Module | Holds |
| --- | --- |
| `follow` | `Follower`, which reads the new lines of Zwift's log, and `now_ms`, the one wall clock |
| `watch` | `Watch`, file-change notices for a folder and the file open in it |
| `screen` | `menu_bar_height`, `size`, and `ScreenWatch`, which reports a Space or screen change |
| `apps` | `is_running` and `AppWatch` match the game by bundle identifier or executable name. They recheck every two seconds and can find a bare game process missed by the workspace |
| `window_text` | ScreenCaptureKit reads the game window for the selected process. A worker uses Vision on the top of the image and, when requested, a separate narrow crop of the workout list. The menu action alone can request recording permission |
| `panel` | `pin_dark`, which keeps the overlay's glass dark in light mode |
| `glass` | `adopt` and `keep`, which put one of the system's numbered glasses on the overlay's glass views, and leave the standard glass for anyone who asked the system for less transparency or more contrast |
| `pointer` | `PointerWatch`, which reports the pointer entering or leaving a `Zone` of the screen and wakes nothing while the pointer is still |
| `sensors` | `Sensors`, read-only Bluetooth that joins devices Zwift has connected. It starts only inside the signed app |
| `status_item` | `StatusItem`, the menu-bar item and its menu |
| `journal` | `Journal`, one ride's journal file, written a line at a time |
| `on_main` | `OnMain`, which holds a value that may be touched only on the main thread |
| `files` | `list` and `read`, the bounded folder and file reads that an app-wide feature runs inside a job. Unlike the rest, they block and are called from a worker |
| `login` | `status` and `set`, which ask macOS through `SMAppService` whether the app opens when the person logs in, and `in_bundle`, without which neither asks anything. Each waits for the system's answer, so the app calls them only when Settings comes forward or its switch is pressed |
| `xtask` | Checks and tooling, never shipped | Its own tools |

## Layout

Paths are under `crates/spur-app/`.

| Path | Holds |
| --- | --- |
| `src/lib.rs` | `spec()`, which starts without disk access, and `app(storage)`, the running app |
| `src/dev.rs` | What only a development build has: the scenes, the Playground and its stories, and `bench_app()`, the test bench's window. The `dev` feature in `crates/spur-app/Cargo.toml` compiles it; the feature is on by default, and `cargo xtask bundle` builds the shipped app without it |
| `src/main.rs` | The app on real storage. A plain launch puts up the overlay. In a development build `--replay` does too, and `--bench` opens the test bench's own window instead; the shipped app reads no argument and no measurement switch, and always starts live |
| `src/log.rs` | All diagnostic logging |
| `src/jobs.rs` | `Jobs`, for all background work |
| `src/app/mod.rs` | The frame's root `State`, init, setup, poll, key, and view |
| `src/app/update/` | App-wide update state, transport, and scenes. The home screen draws what it has to say |
| `src/app/workouts/` | The workouts the overlay can follow, read on a worker with no screen of their own. See [Reads and writes](#reads-and-writes) |
| `src/app/login/` | Whether Musette opens at login, as macOS holds it, with no screen of its own. See [Open at login](#open-at-login) |
| `src/app/screen.rs` | The `Screen` trait |
| `src/app/actions.rs` | Actions, the menu bar, and `gated!` |
| `src/app/preferences.rs` | Preference keys and the values shared by two screens |
| `src/app/storage.rs` | Where preferences and data live, and Zwift's workouts folder |
| `src/app/ride/` | The overlay, its live sources, the menu-bar item, and its stories. See [The overlay](#the-overlay) |
| `src/app/scenes.rs` | `State::scene()`, where every scene starts |
| `src/screens/mod.rs` | The `screens!` list |
| `src/screens/settings/mod.rs` | Settings, the home screen and the only one: the window shows nothing else |
| `src/recipes/mod.rs` | One Playground story per pattern and the `Design/Tokens` page |
| `src/ui/mod.rs` | The shell and the shared controls, free of domain types |
| `src/tokens/mod.rs` | Every color, metric, and type style |
| `tests/app/main.rs` | The one test binary |

A screen is a folder under `src/screens/`. `cargo xtask new screen <name>` writes the four files required by `screen-shape` and a test file. It registers the screen and the test.

| File | Holds |
| --- | --- |
| `mod.rs` | `State`, `impl Screen`, small state methods, and constructors for scenes |
| `view.rs` | `view`. After about 150 lines, split it by region into neighboring files, as `screens/settings/` does with `zones.rs` and `overlay.rs` |
| `keys.rs` | Unmodified keys. A chord is an [action](#actions-and-keys) |
| `scenes.rs` | `SCENES` and the scene functions |
| `actions.rs` | `ACTIONS`, once there are several actions |
| `service.rs` | Jobs, with submodules as needed. No screen has one today; `app/workouts/` has the same shape for a feature with no screen |
| `store.rs` | File storage, once the screen saves anything, with its format in a module under it |

## Rules of the structure

1. **One list of screens.** `screens!` in `screens/mod.rs` has one line per screen, and its first line is `Route::HOME`. `app/` names no screen. A screen builds its `crate::jobs::Jobs` from the waker that `open` and `scene` receive, so each job result wakes the window. `screen-shape` enforces the folder structure and list entry.
2. **One root state.** `app::State` holds the route, each screen's `State` under `screens`, as in `s.screens.settings`, and the frame's state, such as preferences.
3. **Handlers narrow the root state.** Rune has [no lenses](RUNE.md#state-and-handlers), so handlers are closures over `app::State`. Pass the narrowest state a screen function needs, as in `|s: &mut app::State| s.screens.settings.tab = tab`. Pass the root state only when the function needs the route or preferences. `handler-size` limits handlers to two statements.
4. **Screens never import each other.** `screen-imports` rejects imports from another screen. Values shared by two screens, such as `Appearance`, live in `app/preferences.rs`. Copy recipes instead of importing `crate::recipes`, so the recipes remain free to change. `duplicates` accepts a recipe's function copied as it is.
5. **Shared code has no screen dependencies.** `shared-imports` forbids `ui/` and `recipes/` from importing `screens`, `app`, or `spur_core`, except `spur_core::listed!`. You can replace each screen without changing shared code.
6. **Blocking I/O runs in a job.** `blocking-io` allows it only in a screen's service or store, and a feature with no screen keeps its blocking calls in `spur-platform`. The policy can't tell whether a call runs in a job, so a function that blocks takes something only a job has, as `folder::read` in `app/workouts/` takes the job's `Cancel` ([Reads and writes](#reads-and-writes)). The exception is `Preferences`, which writes `rune::prefs::Prefs` from handlers as Rune intends, under `prefs-in-frame`.
7. **Routing stays in the window.** `app::show` switches the route at once. On any other screen, Escape and a back button go to `Route::HOME`; Settings is home and has neither. Every screen's `poll` runs regardless of the route, so a hidden screen can receive a job result.
8. **Scenes reach their state the way the app does.** Name a scene `<screen>/<state>` in lowercase, as in `settings/zones-own-wrong`, and list it in `SCENES`. Each scene starts from `app::State::scene()` and calls the running app's functions, so it can't show an unreachable state. Scenes leave no work pending. The update scenes therefore publish a made-up release through `update::State::publish` and start no check.
9. **A listed enum includes its list.** When a picker, tabs, or a sidebar show an enum's variants, declare it with `spur_core::listed!`. The macro adds `ALL`, so nobody writes the list by hand.

## Reads and writes

`app/workouts/` is the model for reading files. It has no screen, because the rider never chooses a workout: `mod.rs` starts the read and lands its answer, `folder.rs` and `shipped.rs` decide what is read inside the job, and the calls that block are `list` and `read` in `spur-platform`'s `files`. A screen that reads files keeps the same shape in its `service.rs`, where `blocking-io` lets it call `std::fs` itself. Follow these rules.

- Data is available only after a load succeeds. `workouts::State` offers the overlay nothing until its first read has answered.
- `workouts::State::poll` alone changes what is on offer: `Shelves`, the rider's own workouts as `Names` with the workouts Zwift ships behind them, where the overlay finds the workout Zwift starts. One background read brings back both, and a folder that cannot be read still leaves Zwift's own workouts on offer.
- The first read starts when the state is made. The overlay asks for a refresh through `ride::ask_for_workouts_with` each time the game launches. A missing workout prompts one immediate refresh and one delayed retry while it remains active. The overlay remembers up to `MAX_ASKED` requests.
- Each kind of work has its own `Jobs`. Starting a job supersedes the one in progress on the same instance. `is_busy` covers every `Jobs` because tests wait for it to turn false.
- Long jobs check their `Cancel` as they run, as `folder::read` does between files, so superseded work frees its worker.
- Account folders and Downloaded are searched breadth first, skipping links and special files. The limits are `MAX_FOLDERS`, `MAX_SUBFOLDERS`, `MAX_NAMES_PER_FOLDER`, `MAX_FILES` and `MAX_FILE_BYTES`.
- `Jobs::take` returns `Err(Lost)` when a job ends without a result, as a panicked job does. A lost read here is logged and what was on offer stays; on a screen a lost load becomes a failure with Try again. The shipped build ends on a panic instead, so there a panicked job closes the app ([Performance](PERFORMANCE.md#binary-size)).
- Every function here that touches disk is private to the feature and takes the job's `Cancel` or runs from the job's closure, so a handler or a view can't read a file by mistake.
- Nothing here is shown, because nothing here is the rider's to fix while riding. A file that can't be used and a folder that can't be read go to `crate::log`. A folder that is not there is the usual case and is not logged. A screen that reads for a person shows the reason and Try again instead, as `Recipes/Remote` does.
- The person's own folders are read only on a live launch, as `ride::workouts_folder` decides. `Storage::workouts` names the folder, and tests name a temporary one with `Storage::with_workouts`.

A screen that saves follows the same shape with a `store.rs`: writes are pessimistic and run one at a time, the source changes only when the save succeeds, a new value passes the same check as a loaded one, the file is written through a temporary file and a rename, and its format carries a version number that a newer build raises and an older file still reads.

## Remote data

`Recipes/Remote` in `recipes/remote.rs` is the model for a screen that gets data from a server. Copy `Transport`, `Refusal`, `Failure`, `fetch`, `load`, and `poll` into the screen's `service.rs`. Copy `Load` and the recipe's `State` fields into the screen's `mod.rs`. Build `reads` from the waker that `open` receives. The recipe uses `App::handle()` only because a story has no `setup`. Copy the list in `recipes/remote/view.rs` with its `Selection`, and pass the keys to `ui::list_key` from the screen's `keys.rs`.

Start the first load in `open`, as `State::new` does in the recipe. `open` runs for every screen at launch, and `app::show` only switches the route, so the answer is usually there when the screen appears. Reload and Try again load again. Give the screen its own `scene` that starts no request.

- Call the blocking `Transport` only inside a job. Don't add an async runtime. Jobs already run off the main thread, so a runtime adds an unnecessary scheduler and binary size.
- Convert each error to a typed `Failure` where it happens, and send the underlying error to `crate::log`. Show `Failure::title()` and `Failure::message()` in the view, never the raw error. Offline has its own title and message, with Try again.
- `fetch` checks the job's `Cancel` before each attempt. A real transport checks it between reads, so superseded work stops early.
- Retries are bounded by `ATTEMPTS` and limited to what `Refusal::retries` allows. They wait through `Transport::wait`, so tests don't sleep.
- `fetch` rejects a response over `MAX_RESPONSE` as `TooLarge` without keeping a partial response.
- Writes to a server are pessimistic too. Retry only when the server makes repeating the write safe.
- Tests script the fake transport in `recipes/remote/fake.rs`, so they need no network or clock. Until the server exists, copy `Fake` and `Reply` as the stand-in. A script of replies can fail and then answer, which one fixed reply can't.

### Adding a client crate

`std::net` has no TLS, so a product usually needs a blocking HTTP client crate, such as [ureq](https://crates.io/crates/ureq). Read the source of the version you pin. Decide in the transport:

- The connection timeout and the timeout for each read, so an unresponsive server fails as `TimedOut` and releases one of Rune's `MAX_THREADS` workers.
- Which statuses become `Refusal::Unavailable` for `fetch` to retry, such as a 5xx or 429, and which become `Refusal::Refused`.
- How to stream the body so `fetch` applies `MAX_RESPONSE` while it reads. Reading the whole body first defeats the limit.
- The TLS stack and the crate features you need. Turn off the rest.

Keep every call to the crate in the transport because `blocking-io` doesn't recognize its paths. Declare the crate in `[workspace.dependencies]` with an exact `=` version, and inherit it in `crates/spur-app/Cargo.toml` with `.workspace = true`. Commit the `Cargo.lock` that Cargo writes. If the binary exceeds its ceilings, see [Binary size](PERFORMANCE.md#binary-size).

## Storage and preferences

A preference controls the app's setup, such as its appearance or the FTP. The app works without a preference, so it only logs a failed write. Data is anything a person made or would miss, such as a saved list they built. Even one small list goes through its screen's store and write path, because only that path can show a failed save and offer a retry.

- The owner of a preference declares its typed key with `Pref::new`. Read and write it with `s.preferences.get` and `s.preferences.set`. Keys shared by two screens, or by a screen and the frame, live in `app/preferences.rs`, as `APPEARANCE` does, and the overlay's settings in `app/preferences/overlay.rs`. A screen declares a key only it uses in its own `mod.rs`.
- Whether Musette opens at login is not a preference. macOS keeps it, and `app/login/` asks for it ([Open at login](#open-at-login)).
- The key string is the stored name. Renaming a key or changing its type resets the preference to its default for everyone who saved it. A saved key that nothing declares any more is ignored, as the `workout` key of earlier versions is.

## Actions and keys

A screen lists its own `ACTIONS` through `app::gated!`. Settings lists none, because the window has nowhere else to go and nothing to reload. `app/actions.rs` builds the menu bar from every screen's list and matches the same chords in `app::key`, so the menu bar and headless tests agree.

- Make a chord an action instead of a case in `keys.rs`, so it appears in the menu bar. An action with `shortcut: None` is only a menu item, which is enough to open a screen.
- `Scope::Showing` acts while its screen is visible. `Scope::Anywhere` acts on any screen, as Check for Updates… does. Neither acts behind a modal.
- A row's `run` calls one operation that does nothing when unavailable. The control uses the same check for its enabled state.
- `app::key` ignores keys while anything is modal. Otherwise, it tries the actions, then the current screen's `keys.rs`.

## App-wide features

A feature that belongs to no screen lives in its own folder under `app/`, with its state on `app::State`. `app/update/` is the model. Copy its shape:

- **State and work.** `update::State` owns a `Jobs` for each kind of work, and `app::poll` polls it beside the screens. A call that blocks or starts a process lives in `spur-platform`, because `blocking-io` covers all of `app/`.
- **On screen.** The feature draws nothing itself. The home screen reads its state and shows it in the screen's own style: Settings puts a chip in its title band when a newer version is waiting, and a card at the top of the page while `update.open` is true (`screens/settings/update.rs`). The card's mark follows the check: an arrow while there is something to fetch, a tick when the app is up to date, an exclamation mark when the check failed. The card is part of the page, so nothing is modal and the tabs stay in reach.
- **Actions and scenes.** `actions()` in `app/actions.rs` and `scenes()` in `app/scenes.rs` each add the feature's list after the screens'.

### Updates

The app reads the feed that `updates` in `app.json` names ([Shipping](SHIPPING.md#updates)). Only a launch with no arguments and without `SPUR_MEASURE` checks, which `main.rs` decides: once at launch, then every 24 hours through `Tx::wake_after`. Tests, scenes, `look` and `perf` build `State::new`, which never asks.

A check the person asked for shows its result in the card, and a failure there has Try again. A check nobody asked for shows the chip in the title band when it finds a newer version. Its failure goes to `crate::log` and changes nothing on screen.

The pill offers the newer version too. `update::State` stays the owner of what is available. Each check that answers is handed on once through `report`, and `app::poll` passes it to the overlay through `ride::offer_update`: the newer version, or none. The overlay keeps only which version is on offer and what the rider did about it, so Later lasts until the next check reports the version again, and nothing is saved.

Update installs the version in place. The pill, the menu row and the card's button all reach `app::install_update`, which calls `update::State::install` and hands the overlay each `Step` once:

| Step | When | What follows |
|---|---|---|
| `Began` | The feed names an archive and the install job started | The pill's notice reads "Updating to …" with nothing to press |
| `Installed` | The new version is where the app was | The app quits, and a helper opens the new version once it has |
| `Retry` | The archive could not be fetched for want of a connection | The pill offers the version again; an open card says the Mac is offline |
| `HandedOver` | The feed has no archive, or the install failed any other way | The download address opens in the browser, as it did before 0.6.0, and the notice is put away |

The work is `install` in the `update` module of `spur-platform`, reached through `Transport::install` so tests replace it. It downloads the archive to a new folder in the temporary folder, reads the list of entries and stops at a link or a path that leaves the folder, unpacks it, and then checks the app inside. That app must have the running app's identifier, a Developer ID signature from the running app's team, a notarization macOS accepts, and the version the feed named. Only then is the running bundle renamed aside and the new one renamed into its place. Nothing from the feed or the archive is ever part of a shell command. A copy that is unsigned, signed ad hoc, or run by macOS from a translocated folder can't replace itself, so there Update opens the download address.

### Open at login

Settings' Overlay tab ends with the switch "Open Musette at login", off until the rider turns it on. `app/login/` holds its state, `login::State`, and Settings draws it (`screens/settings/overlay.rs`).

- macOS keeps the answer, not the preferences: the rider can also take Musette out under Login Items in System Settings. `login::State` saves nothing and shows what macOS last answered. It asks each time the window comes forward (`app::focused`) and after each change, and only on a live launch, which `main.rs` decides with `enable`. It asks nothing at launch, when a Mac that is still logging in answers slowly.
- The switch shows macOS's answer, never the press. `set` asks for the change and then reads the status. A change macOS did not make leaves the switch as it was, and the row's note says what the rider can do: allow Musette under Login Items for `Status::NeedsApproval`, or add or remove it there for a `Problem`. Nothing is a dialog.
- `Service` is the seam. `Live` calls `status` and `set` in `spur-platform`'s `login`, which ask `SMAppService` only inside an app bundle. A test gives `State::service` a fake, and a scene calls `State::preview`, so neither reaches the real list.
- With no service, as in a replay, a test or a measurement run, or with one that answers `Status::Unavailable`, as `cargo run` does, the switch is drawn unavailable and its note says it needs the signed app. `can_change` decides both the look and whether a press does anything.
- A launch at login is a plain launch: macOS starts the app with no arguments, so `main.rs` runs it windowless and as an accessory, with the menu-bar item and no Settings window; the pill peeks as it does at any launch.

## The overlay

The overlay is the pill over the film. It is an app-wide feature in `app/ride/`, with its own state, `Overlay`, in its own panel. `app::State` keeps a `ride::Link`: the overlay's handle and the window's handle. Tests, scenes, and measurement runs have none.

| File | Holds |
| --- | --- |
| `mod.rs` | The doors everything else uses: `send`, `reading`, `apply_settings`, `offer_workouts`, `ask_for_workouts_with`, and `offer_update` |
| `launch.rs` | `launch`, which tells a plain launch, `--replay`, `--bench`, and everything else apart, and `workouts_folder` |
| `overlay.rs` | `Overlay`, which owns the `Ride` |
| `follow.rs` in `overlay/` | Which workout the ride follows: the one Zwift's log starts, found by the number on its start line or by its name, and nothing else. It also reads the log, on a live launch holds the first read for up to `WORKOUTS_WAIT_MS` until the workouts have loaded, and asks for the workouts to be read again when Zwift launches or starts one that nothing has |
| `library.rs` | `Finder`, the seam for finding a workout by name or by the number Zwift logs, `Names`, a source that holds its workouts, and `Library`, every source offered so far |
| `builtin.rs` | `Builtin`, the workouts Zwift ships, found by number or by name, and `Places`, where its install keeps them. `app/workouts/` reads them on a worker with `load_shipped`, only on a live launch (`builtin_places`), and nothing of Zwift's is ever written |
| `learned.rs` in `overlay/` | `tell_ftp`, which has the window save the FTP that Zwift's targets showed, through `save_learned_ftp` |
| `clock.rs` in `overlay/` | `poll`, which wakes when the ride says the next thing changes and rests until then, and `ask_wake`, the one place the ride's wake is asked for |
| `reach.rs`, and `reach.rs` in `overlay/` | `zone`, the part of the screen a pointer must be in to touch the pill, and `listen`, which has the panel listen for the pointer only there or while the pill is held |
| `measure.rs` in `overlay/` | `report`, the counts `cargo xtask ride` reads |
| `face.rs` | `Face`, what the pill shows for a `Snapshot` |
| `pill.rs` | The pill and the bar it opens into |
| `motion.rs` | `Morph`, the kind of change the last change of face was, and `Tuning`, the motion values the bench can change while it runs |
| `moves.rs` in `pill/` | `Moves`, every transition the pill and the bar use, picked by the spot, the `Morph` and the `Tuning`; the values are in `tokens/overlay/morph.rs` |
| `digits.rs` in `pill/` | The countdown drawn one glyph at a time, each in three nested boxes (blur, way out, way in), so the glyphs that change roll as the system's numbers do |
| `numerals.rs` in `pill/` | The curves of that roll, drawn from the two springs in `tokens/overlay/numeric.rs`, and the turn each glyph waits for |
| `numeric_text.rs` in `spur-core` | `Rolling`, which glyphs of a changed number arrive and leave; the overlay keeps one for the countdown in `crates/spur-app/src/app/ride/overlay/roll.rs` |
| `panel.rs` | `Spot`, the five places the pill rests, `Screen`, and the panel's placement: a strip as wide as the screen in the spot's row |
| `carry.rs` | The arithmetic of a drag: `Carry`, where a held pill is and which spot it would land in, and `Settle`, the strip's sampled spring to another row |
| `carry.rs` in `overlay/` | What `Overlay` does with a press: a press that stays within `CLICK_SLOP` is a click and does what `Control::Bar` does; past it, a drag: pick up, follow the pointer, put down, save the spot, and step the settle |
| `hint.rs` in `overlay/` | `Hint`, whether the line under a rested-on pill is up, and `HintLine`, what it says: what a click does now and the keycaps `keycaps.rs` makes from the control's chord. `crates/spur-app/src/app/ride/pill/hint.rs` draws it |
| `offer.rs` in `overlay/` | `Offer`, the newer version the checker reported and what the rider did about it; `Notice`, what the pill says of it, shown only on a pill in view with no workout running; and what Update and Later do |
| `notice.rs` in `pill/` | The notice in the quiet pill: the version that is ready and its two actions, each a button of its own inside the glass, so a press on one never reaches the pill's click or drag; or one line that says the app is updating. Its values are in `tokens/overlay/notice.rs` |
| `landing.rs` | `Landing`, the click-through strip that outlines the nearest spot while the pill is held, and `Mover`, the handles a drag moves |
| `sources.rs` | `install`, which makes the panel with the saved settings, its window down, and starts the log, Zwift, and screen watches |
| `presence.rs` in `spur-core`'s `ride/` | `Presence`, who decides whether the pill is in view: it follows Zwift until the rider hides or shows it, and a peek keeps it in view for `PEEK_MS` |
| `presence.rs` in `overlay/` | The panel's window, which is up only while the pill is in view: the launch's peek, `peek` for a second launch, and the beat between the window coming up and the glass entering it |
| `live.rs` | Bluetooth: started once, joined when Zwift starts, let go when it quits |
| `feeds.rs` | `Feeds` picks one source per sensor. An automatic source can yield to another after three seconds of silence. Zero is a valid reading. A malformed packet leaves the timeout unchanged |
| `window.rs` | One opt-in capture at a time while a visible overlay needs a missing interval or power reading. Replaced requests are cancelled. Live results expire 2.5 seconds after the request started. An open bar can reuse just the chart across fresh reads of the same block for up to 7.5 seconds |
| `translate.rs` | Bluetooth packets to ride events |
| `log.rs` | Zwift's log lines to ride events |
| `journal.rs` | The ride journal's lines, for comparing a ride with a recording of Zwift |
| `menu.rs` | The menu-bar menu and `CHORDS`, the global shortcuts. While a newer version is known the menu has the row `UPDATE_ROW`, which does what Update in the pill does; with none known, a build that has an update feed offers Check for Updates… there, which opens Settings on the update card. The app's name and version sit above Quit. `status.rs` in `menu/` writes the two status lines at its top |
| `controls.rs` | What a menu row or shortcut does |
| `shell.rs` | Puts up the menu-bar item and registers the shortcuts |
| `workout_file/` | A Zwift `.zwo` file to a `Plan` |
| `replay.rs`, `scripts.rs` | Scripted rides for `--replay` and the stories |
| `stories.rs` | The overlay's Playground stories, which `look` renders |
| `placed_stories.rs` | The stories for the bottom spots, a held pill, and the landing outline |
| `offer_stories.rs` | The `Overlay/Update/…` stories: the pill offering `STORY_VERSION` in each state that shows the notice, and `UPDATING`, the pill while the app installs it |
| `motion_stories.rs` | The `Overlay/Motion/…` stories, each a scripted change that R replays and `cargo xtask motion` records as filmstrips; `step.rs` in `motion_stories/` holds what a step does |
| `bench/` | The test bench for `--bench`: its own window, with the overlay on a stage and a deck of rows below; its clock, timeline, moments, keys and pokes. Also the `Overlay/Test bench` story |

- Settings, the menu, and a drag change the pill's position through one function, `app::set_position`, which saves the preference and moves the pill.
- The panel never follows the pointer. Sideways travel is an offset inside the strip, and only a change of row moves the window, stepped from `poll` on the same spring the offset uses.
- The saved settings reach the overlay when it is made, before its first frame.
- Zwift's log supplies the workout name and a number on the start line. `Library::resolve` checks the number first. When that number is missing from the library, `find_unlisted` excludes built-in plans with a different number and still considers local files and synced rides. Without a number, the usual name lookup applies. `name_key` ignores case and spacing around a plus suffix and preserves the level. Add a plan source by implementing `Finder` and passing it to `offer_workouts`.
- If Zwift supplies no matching plan, the worker looks for the named indoor variant in TrainerRoad’s installed Mac app. It reads the bounded ASAR index, decompresses only the bundled SQLite database in memory, and queries a single matching course. It leaves account files alone. Only matched plans stay in memory for the Zwift session. During a lookup the overlay holds the remainder of one log batch for up to two seconds so skips and pauses replay in order.
- A missing or unsupported plan stays in the numbers-only phase. When the rider enables the window reader, `Overlay::settle` can add the observed countdown and target to the display snapshot. The full plan always owns its own clock. Fresh Bluetooth watts take priority. The reader cannot write to the trainer, affect FTP or ride totals, or save images or recognized text in the journal.
- The rider never has to type an FTP. Zwift keeps it on its servers, so nothing on the Mac states it, but every target Zwift sets is a share of it, to the nearest `TARGET_STEP_WATTS`, and the workout says which share. `FtpLearner` takes each target as a stretch of FTPs that could have given it and answers with the FTP the most targets allow. A trainer matched to a separate power meter is sent nudged numbers, which show as targets off those steps; after `NUDGED_AFTER` of them the targets are set aside, they stop counting as evidence of a skipped block, and each steady block's target is read from the power the rider held through it. `Ride::ftp` is the FTP in use, `Config::learn_ftp` is off when the rider typed their own in Settings, which then always wins, and the answer is saved as `LEARNED_FTP` so the next launch starts from it.
- The pill is in view only while it has something to show. With Zwift closed it is away and its window is down, so nothing of Musette lies over the rider's other work. Opening Zwift brings it and closing Zwift takes it. Opening Musette, at launch or again while it runs, brings it for `PEEK_MS` so the launch is seen to have worked, since there is no Dock icon; a pill the pointer rests on or holds stays for as long as it does. The rider's Hide or Show from the menu or the shortcut wins until Zwift next opens or closes. The `Snapshot`'s `hidden` is the one answer, and the menu's row reads it.
- The glass comes from behind the screen's edge at its spot and goes back there (`Moves::hide`). Rune shows a window with its motion settled, so the window comes up empty and the glass enters `RISE_BEAT_MS` later; on the way out the window fades for as long as the glass takes to leave. A story's fixture shows its pill as a rider who asked for it would, so the stories with Zwift closed still draw one.
- The update notice never takes room from a workout, and never shows in a launch's peek. It shows while a pill the rider asked for waits for Zwift, has no workout to follow, or has finished one, and steps aside when a workout starts, is paused, or cannot be timed. The open bar never draws it. The menu row stays for as long as a newer version is known.
- Headless runs don't draw overlays, so each state of the pill is a story.
- The overlay is on screen for hours, so what it costs at rest is checked: see [The overlay during a ride](PERFORMANCE.md#the-overlay-during-a-ride).
- Motion never holds information back: the face changes at the same moment it always did, and only how it gets there animates. `Overlay::settle` records the `Morph` with the new face.
