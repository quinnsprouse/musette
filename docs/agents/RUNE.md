# Rune

Rune is pre-release. `Cargo.toml` pins `rune` and `rune-kit` to one revision. Rune accepts issues but not pull requests, so Spur works around missing features. [Known gaps](#known-gaps-and-how-spur-handles-them) lists each workaround. Every fact in this guide was checked against the pinned source. A new pin can change any of them.

## Read the source

After a build, the pinned source is in `~/.cargo/git/checkouts/rune-*/<first 7 characters of the revision>/`. Check an API there before you use it. If the source differs from your memory of Rune, trust the source. Rune keeps its platform-free types, such as `Latest` and `Prefs`, in `crates/rune-core/`, and `rune` re-exports them. Spur uses these parts:

- `crates/rune/README.md`, under the headings Core model; Views, state, and background work; Layout rules; Motion, rendering, and materials; Text, editing, and key routing; Key routing; Windows, trays, overlays, and media; Accessibility; Launching fast; Agent tooling.
- `crates/rune/src/shortcuts/README.md`, which covers native menus and `Shortcut` strings.
- `src/prefs.rs`, `src/latest.rs`, `src/playground/testing.rs`, `crates/rune-kit/README.md`, `CHANGELOG.md` and `examples/`.

To move the pin, run `cargo xtask rune <revision>`. When it passes, check this guide against the new source. Remove each gap that Rune has closed, along with its workaround.

Rune builds with its own copies of a few crates, such as `winit`. Cargo applies a patch only from the workspace that builds, so the root `Cargo.toml` repeats Rune's `[patch.crates-io]` table at Rune's revision. The command moves those lines with the pin. When Rune patches a new crate or drops one, `the_workspace_repeats_runes_patch_table` in `xtask/tests/rules/rune.rs` fails until the table matches.

## State and handlers

- `El` is untyped. A handler names its state type, as in `|s: &mut app::State| ..`, and Rune downcasts to that type when the event arrives. A wrong type compiles, then panics with "handler registered for a different state type than the app's". The audit test clicks one control of each kind in every scene, which catches the mismatch.
- Rune has no lenses, so every handler receives the root state and narrows it itself ([Rules of the structure](ARCHITECTURE.md#rules-of-the-structure)).
- `AppSpec::init` is a plain `fn` that the Playground uses to build every scene's state. That is why `app::init` uses memory storage. `App::init` in `lib.rs` takes the closure that opens real storage.

## `Latest`

`crate::jobs::Jobs` wraps `rune::Latest` and handles the last two limitations below. Use `Jobs` for background work instead of a bare `Latest` ([Reads and writes](ARCHITECTURE.md#reads-and-writes)).

- A newer request supersedes the older ones. A request that hasn't started never runs. One already running finishes, but its answer is dropped. Dropping the `Latest` supersedes everything it was asked in the same way.
- Two requests can run at once. A worker clears the `Latest`'s `driven` flag before it runs a job, as `latest/pool.rs` shows. A newer request can then start on a second worker while the first still runs. Reads can overlap because the stale answer is dropped. For writes, keep one change in flight so that two saves can't reach disk out of order.
- `Latest::default()` has no waker. Its answers arrive without waking the window and wait for something else to cause a frame.
- `is_pending` becomes false as soon as an answer arrives, before `poll` takes it. A job that panics, or a `request_opt` whose work returns `None`, settles without an answer or waking the window. `Jobs` reports either case as `Lost`, which `poll` sees on the next frame caused by something else.

## Menus, shortcuts and preferences

- Spur's menu items use `MenuItem::keys_first`. A chord goes to the focused element, then to modals, then to `on_key`. The menu item runs only if none takes the chord. Picking the item from the menu always runs it. Rune's README gives the full key order in Key routing, under Core model.
- With ⌘ held, a key that types one character arrives as a lowercased `Key::Command(c)`, both in a window and in a headless script.
- `Prefs` stores JSON in `prefs.json`, in `~/Library/Application Support/<id>/`. `RUNE_PREFS_DIR` replaces `~/Library/Application Support`. Each `set` rewrites the whole file on the calling thread through a temporary file and a rename. If the write fails, the value stays set in memory for the rest of the run. A file that doesn't parse moves to `prefs.json.bad`, and the store starts empty.

## Playground, scenes and headless flags

`App::playground` is a storybook inside the window. In a debug build, open it with View ▸ Playground or ⌘⇧D. A scene gets a fresh state each time it opens. A story keeps its own state until the Playground closes. A page draws the app's real state. R recreates the state and runs the story's `'r'` trigger.

A story has no `setup`. For background work, it gets the window's waker from the `recipes!` list in `recipes/mod.rs`, as `Recipes/Remote` does with `(waker)`. Its `Story::poll` runs on each frame while the story is visible.

Rune's README documents its headless flags and `--script` format under Agent tooling. `cargo xtask look` passes them for you. You need them only to script your own check. These details are absent from the README:

- Spur adds `--list-stories` and `--list-sizes` in `main.rs`, which `look` reads to know what to render.
- `--scale` defaults to 2, and `look` passes 1.
- A `menu-pick` step answers a `ui::picker` by position, as in `{"type": "menu-pick", "id": "1"}`, because the picker numbers its items from 0.

## Headless tests

`spur::app(storage).headless_runtime(size, Env::new(dark, 1.0))` builds the app without a window. Two limitations matter in every test:

- `setup` gets a waker that does nothing, so a background answer arrives only when a frame runs `poll`. Use the helpers in `support.rs` to run frames until it arrives ([Testing](TESTING.md#helpers-in-supportrs)).
- There is no menu bar. Test a menu item by calling `(action.run)(s, tx)` inside `rt.update`. Also test it through the real binary with a `--script` `{"menu": ..}` step, launched as `tests/app/settings.rs` launches it.

Tests also use these calls:

- Change state with `rt.update(|s, tx| ..)`. A direct assignment to `rt.state` doesn't re-run the view.
- `rt.accessibility_action(key, action, data)` runs an assistive action and skips hit testing. To test the pointer's path, post `rt.pointer_down` and `rt.pointer_up`.
- `rt.resolve_popup(Some(id))` answers the open pop-up menu.
- `rt.open_playground(story, variant)` opens a story and runs its `'r'` trigger. `rt.playground_state::<S>()` returns the story's state, or `None` on a page. `rt.playground_element(key)` searches only the stage. `rt.playground_trigger('a')` runs a trigger.

## Known gaps and how Spur handles them

- **A table keeps the focus and names its selected row.** `ui::data_table` identifies the selected row with `active_descendant`, so focus never moves from row to row. Pressing a button focuses it. The screen's `keys.rs` therefore passes keys to the table with `ui::list_key`, and returns `false` instead while a text field has focus. To move focus from code, set a text field's `TextEdit::focused`, or call `Tx::focus` with any other element's key.
- **`.disabled(true)` doesn't stop a press.** It dims the control for assistive apps and removes it from the Tab order. Its `on_press` still runs, and a field with an `on_edit` still takes focus. Attach a handler only while its control is available. Give a control a `ui::Press` and a text field a `ui::Edit`, then call `.when(available)` on it. Each draws the disabled appearance when off.
- **`rune_kit::Dialog` doesn't pad its body.** Without `fit()`, its panel is fixed at 368 points high. Build dialogs with `ui::dialog`, which pads the body and fits the panel to it.
- **The kit dialog's close button is always active.** `Dialog::on_close` runs from the close button, Escape, and a click outside. The button can't be disabled. While work is pending, make the close handler do nothing.
- **`on_edit` must always return a field.** A field inside an `Option` is absent while the `Option` is `None`, so its accessor falls back to a spare field. One of several fields picks its field by position and has no gap to fill, as `floor_field` in `screens/settings/fields.rs` does. Rune drops the accessor once the field leaves the tree, so a spare is never edited.
- **Spur matches a `KeyEvent` to an action's `Shortcut` itself.** AppKit matches a key equivalent by the character typed. Following that rule, `is_pressed` in `app/actions.rs` compares the lowercased `Key::Command` with the last of `menu_keycaps()`. It also compares the modifiers. ⇧⌘Z matches because it arrives as `Key::Command('z')` with `shift` held. A chord on a named key, such as ⌘↩, doesn't match and fails `tests/app/actions.rs`. Rune's `Chord::matches_tx` matches named keys and follows the keyboard layout, so move `is_pressed` to it before adding such a chord.
- **Nothing tells the app that the Playground is open.** In a scene, a chord such as ⌘, runs `on_key` on the scene's state, so its effect shows on the stage. On a page, the same chord acts on the real state, hidden behind the Playground. A story with its own state receives no app chords. An item picked from the menu bar always acts on the real state.
- **The Playground's stage is narrower than the window.** At the default window size, a scene on the stage is narrower than `tokens::MIN_WINDOW`, so its columns crowd. Judge a scene's layout from `cargo xtask look`. Use the Playground for stories and for stepping through states.
- **A `focus_group` takes the arrow keys before `AppSpec::on_key`.** Spur's tab lists and segments are not focus groups, so the arrows still reach the table after a click on either. Outside a group, though, Rune marks only the selected item as selected and says nothing about the others.
- **`Playground::dark` sees only the state.** `app::playground_dark` therefore gets the System appearance from `spur_platform::dark_appearance()`. In a headless run, that is the Mac's appearance regardless of `--theme`, so `look` writes the appearance preference for each theme. A story gets only its own state, so it follows the stage's appearance and always draws with Increase Contrast off. As a page, `Design/Tokens` draws with the app's palette, including Increase Contrast.
- **A `--scene` launch runs the real `init` first.** Rune gives `init` no hint of the scene, which applies afterward. So `init` still reads the preferences and starts the first load. The scene starts from `app::State::scene()`, which replaces all of that state.
- **Headless Tab visits buttons.** A test runtime starts with Keyboard navigation on. A Mac has it off by default, so Tab moves only between fields and lists. Call `rt.set_full_keyboard_access(false)` to test that case.
- **A focused field keeps ⌘Z, ⇧⌘Z, ⌘A, ⌘C and ⌘X.** It takes them before `on_key`, even with nothing to undo. The app's Undo therefore never runs from a chord while a field has focus. Undo picked from the menu bar still runs, so `undo` checks the field's focus first.

## Patterns

Each pattern has a working recipe in the `recipes!` list in `recipes/mod.rs` and in the Playground. Copy the recipe. These notes cover only what a recipe can't show.

- **Layout** follows CSS flexbox. Put `.min_h(0.0)` on each column between a bounded ancestor and a scroll viewport, or the viewport grows to fit its content and never scrolls. Rune's README lists more flexbox traps under Layout rules.
- **Lists** (`Recipes/List`). Give every list a `Selection` and pass its keys to `ui::list_key`, even when selecting a row does nothing else yet. Without them, the arrow keys, Home, and End do nothing in the list. A row's own press, such as a pin, captures the item's ID because its index can change between the frame that drew it and the press. The one exception is a sample table in the gallery: `ui/gallery/tables.rs` passes no selection to `ui::data_table` and keys its rows with `ui::RowKeys::own`.
- **Dialogs** (`Recipes/Dialog`, `Recipes/Confirm`). Ask before a change the person can't undo, and give that choice `ui::danger_button`. The accent button is the safe choice. A change they can undo needs no dialog.
- **Forms** (`Recipes/Form`). `ui::NameRule` is for a name nothing stores. The type that stores a value validates it, as `Ftp::new` does for the FTP Settings saves, so it can load every value it saves.
- **Accessibility.** Mark the chosen item of a set with `focus_selected`, as `ui::tab` and `ui::segment` do. Keep `.checked` for checkboxes and switches, because on a button it makes a toggle button.
- **rune-kit.** `Toolbar` has a fixed height of 48 points and fixed padding. `SidebarRow` has fixed insets. Build window chrome from `ui/` and read the kit's source only for how its controls behave.

## Native caveats at this pin

- Only `.window_drag()` regions move the window because `lib.rs` sets `Chrome::drag_regions`. In a new header or title band, mark blank space with `.window_drag()`, as `ui::title_band` does.
- The traffic lights keep AppKit's size and pitch. Spur can only move them with `ui::TRAFFIC_LIGHTS`. `look` reports any element that overlaps them.
- The window is opaque, so `SystemMaterial::Glass` draws the element's fill instead, as every headless render does. Check a material in a real, transparent window.
- Rune builds the accessibility tree only once an assistive client asks for it.
- The accessibility attribute AXSelectedRows is always empty because AccessKit counts only item roles, such as a list item or a tab. A table row isn't one. Assistive apps follow the active row through focus.
- Escape during a dead-key composition commits the accent instead of cancelling it.
