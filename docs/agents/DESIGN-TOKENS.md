# Design tokens

`crates/spur-app/src/tokens/` defines every color, metric, and type style. The rest of the app uses these names. The `Design/Tokens` page renders them from the code. Open it in the [Playground](RUNE.md#playground-scenes-and-headless-flags), or run `cargo xtask look --scene Design/Tokens` and read `.scratch/look/design-tokens-*.png`.

## Where each kind lives

| File | Holds |
| --- | --- |
| `tokens/scale.rs` | The space and radius scales, border and focus widths, icon sizes, motion |
| `tokens/typography.rs` | Font files and families, weights, the type scale |
| `tokens/palette.rs` | Color roles for light and dark, and what Increase Contrast changes |
| `tokens/surfaces.rs` | Shadow stacks and hairlines, as `Palette` methods |
| `tokens/kit.rs` | The theme mapped onto `rune_kit` controls |
| `tokens/components.rs` | Window, shell, and `ui/` control measurements, and each part's radius |
| `tokens/settings.rs` | The Settings window's own inks, from its design board. `settings_ink` returns them, and Increase Contrast strengthens them there |

Keep a measurement used by one screen in its `metrics.rs`, as the zone table's column widths are in `screens/settings/metrics.rs`. Deleting the screen then deletes its measurements. Shared control measurements go in `tokens/components.rs`.

The Settings window is always dark and takes its colors from `settings_ink`, never from `Palette`. `Palette` and the `ui/` controls still draw the Playground, the gallery and the recipes.

## How names read

- A scale step is named for its scale and size, smallest first, such as `SPACE_XS` or `TEXT_XL`. `TEXT_CELL` uses `TEXT_M`'s size with a taller line for table cells.
- A component measurement names its part: `SIDEBAR`, `ROW`, `CONTROL`. A radius role names the step a part uses, so `RADIUS_PANEL` is `RADIUS_XL`. Change the role to change one part, or the step to change every part that uses it.
- A name identifies a role or a place on a scale, never a value, so `SPACE_M` stays accurate when the scale changes.

## Choosing between similar roles

When names alone don't settle a choice, follow the shared controls in `ui/`.

- Text emphasis decreases in this order: `text`, `secondary`, `tertiary`, `muted`. `text` draws titles, names, and whatever is selected. `secondary` draws a table's cells and an empty state's detail. `tertiary` draws labels and metadata, such as a sidebar group label, an inspector field name, or a tab's count.
- `muted` draws placeholders and the faintest marks, such as an unpinned pin or an unselected sidebar row's count. Use it only on resting fills. On `selected`, `nav_selected`, or `pressed`, it falls under 4.5:1 in light or dark. Use `tertiary` there, as a selected sidebar row's count does.
- Icons use `icon`. `faint` draws less prominent glyphs, as on an unselected segment or a pop-up's chevron. Never use it for text. In light, it misses the text contrast threshold on every fill.
- `selected` marks the chosen item in a list with the accent's hue. The current location uses a neutral fill: `nav_selected` in the sidebar, `control` for a header tab. A selected card has an `accent` edge.
- `line` divides regions under the header and column labels, and beside the inspector. `row_line` divides the rows of a table or a form group. `card_border` outlines a card or a group.
- `MOTION_SMALL` moves a control or an overlay. `MOTION_LARGE` moves a panel, as the shell's panel moves when the sidebar hides.
- `p.elevation_control()` lifts a control off its track, as for the selected segment. `p.elevation_panel()` raises a surface off the window, as for the shell's panel. `p.elevation_overlay()` floats a dialog over the app.

## Using tokens

- Try a control from `ui/`, then a composition of controls, then a `rune_kit` control with `tokens::kit(p)`. Create a control in `ui/` only after those options. Screens rarely need their own styling.
- Don't copy a token's value. The Theme [rules](GUARDRAILS.md#source-policy) allow numbers in a `metrics.rs`, but copying `8.0` for `SPACE_M` there won't follow a theme change. Name the token, or build from it, as `ui/gallery/metrics.rs` builds `TABLE` from `ROW`.
- Use a whole type step. `TEXT_M.style(weight)` sets size, line height, and tracking together. Choose the weight, but don't use another step's line height.
- Use each state's role for hover, pressed, selected, focus, and disabled. Don't replace a state with opacity or merge two states. Keep focus visible.
- Draw rules between rows or regions with `p.hairline` or `p.leading_hairline`. These inset shadows take no space. Children paint over a `border`, so inset them by its width, as `framed` in `ui/shell.rs` does.
- Apply a complete elevation stack. Don't rebuild a shadow by hand.
- Animate only to show a change, and stop at rest. Under Reduce Motion, Rune lands springs at once, so screens need no separate check.
- Reserve status colors for status. Don't reuse `success` or `danger` as a category color because the hue fits. They color graphics such as a status dot. For text, use the `_text` form.
- Hide a decorative icon or dot from assistive technology with `.a11y_hidden()`, as `ui::avatar` does.

## When no token fits

A missing token is a theme gap. Report the missing role and what you used meanwhile. Keep going, but don't take the nearest similar color or add an alias that hides a literal.

Add a token when the task asks for a design change or a new control has a role nothing covers. Put it in the file for its kind, with a value for each appearance. If `rune_kit` controls should draw it, map it in `tokens/kit.rs`.

- Two roles can share a value and still be two roles. Don't merge a focus color and a category color because they match today.
- A foundation change affects every screen. To change one element, use another token or a control variant.
- Column widths, grid ratios, window sizes, and positioning math are named structural measurements, not theme scale steps. Compute a sum from its parts, as `ui::row_width` sums a table's tracks.

## Known gaps

The owner has not decided how to close these gaps. Resolve them in `tokens/` and `ui/` as design changes, not in a screen.

- Filled secondary controls, `secondary_button` and `popup_button`, hover with `p.hover` over `p.control`. The palette has no hover role for a filled control, so their hover barely shows.
- In light, on `pressed`, `faint` glyphs measure 2.80:1, as on an unselected segment's icon or a pop-up's chevron while held. `muted` text measures 4.40:1, as on a sidebar row's count while held. `tests/app/contrast.rs` exempts exactly these two. Fixing them takes a darker `faint` and `muted` or a lighter `pressed`.

## What a theme can't reach

`tokens::kit` maps the theme onto every `rune_kit` control, but Rune fixes some of their geometry at this pin, such as the corners of the `Dialog` panel. If that geometry matters, build the control in `ui/`. Native window chrome and menus belong to macOS.

## Customizing

Use [the theme skill](../../.agents/skills/spur-theme/SKILL.md). Change type, shadows, and motion in their respective files [above](#where-each-kind-lives). Other changes start here:

| To change | Edit |
| --- | --- |
| Brand color | `accent`, `accent_pressed`, `on_accent` and `selected`, in both palettes in `tokens/palette.rs` |
| Neutral character | Surfaces, text and edges, in both palettes |
| Fonts | `FONT_FILES`, `FONT_UI` and `FONT_DATA` in `tokens/typography.rs`, with the files and their license in `assets/fonts/` |
| Density | The space scale in `tokens/scale.rs`, then row and control sizes in `tokens/components.rs` and each screen's `metrics.rs` |
| Corners | The radius scale in `tokens/scale.rs`, or one part's radius role in `tokens/components.rs` |
| Icons | SVGs in `assets/icons/`, as [Assets](ASSETS.md) describes |

- Author each dark value. Never derive dark by inverting light.
- `FONT_UI` and `FONT_DATA` name the family declared in the font files, not a file name. `mdimport -t -d2 <file> 2>&1 | grep -A2 name_family` prints that family. The Spotlight lookup, mdls, prints `(null)` for a file it hasn't indexed. When no bundled or installed font has it, Rune uses a system font without an error. `FONT_DATA` is the family a style's `.mono()` selects.
- `tests/app/contrast.rs` and `tests/app/theme.rs` test color readability ([what each proves](TESTING.md#the-apps-test-binary)). Judge appearance in the renders.
