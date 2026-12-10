---
name: spur-theme
description: Customize Spur's look or apply a brand, design file, or reference theme. Use to change colors, fonts, density, corners, or motion across the app through its tokens, or to change its name and identifier.
---

The theme lives in `crates/spur-app/src/tokens/`, and screens follow it. Find where to make each change in [Customizing](../../../docs/agents/DESIGN-TOKENS.md#customizing).

## Work out the change

1. Run `cargo xtask look --scene Design/Tokens` and read `.scratch/look/design-tokens-*.png` to establish the baseline.
2. Change only what the request asks for. A brand color isn't a request to change spacing.
3. Map each reference color to its role: canvas, surface, primary text, quiet text, focus, or primary action. Set that role. Don't choose by nearest value or merge roles that share a value.
4. Preserve meaning. Keep status colors for status and selected rows visually distinct from hovered rows.
5. When asked to match a reference, keep its exact values. Don't round them onto the scale.

## Change it

- Edit definitions only in `tokens/`. If changing the look requires a screen edit, find and fix the missing role or token bypass.
- Set a brand color in every role Customizing lists for it, in light and dark.
- Check that `with_increased_contrast` in `tokens/palette.rs` still makes sense for the new values.
- Add a role only when no existing role covers its meaning ([When no token fits](../../../docs/agents/DESIGN-TOKENS.md#when-no-token-fits)).
- For a font, follow the Fonts row of Customizing and record the font in [Assets](../../../docs/agents/ASSETS.md).
- For a new name or identifier, edit `app.json`. The app reads its name from `spur::TITLE`. Search the source for the old name and replace any literal with `TITLE`. A new identifier starts from an empty [data folder](../../../docs/agents/SHIPPING.md#where-data-lives).

## Verify

Run [the loop](../../../AGENTS.md#one-loop). Read `design-tokens` first, then the scenes and recipe stories in light and dark at both sizes. Check headings, body text, controls, repeated surfaces, `recipes-dialog`, and `recipes-form`. Stories draw without Increase Contrast, so judge that appearance in `settings-contrast`. Find a render of each changed token to verify it.

## Report

Report what changed, its effects across the app, and any theme gaps. Name what stayed unchanged, such as the app icon's artwork. If the identifier changed, report that the app starts from fresh preferences and data. If a density change breaks `tests/app/layout.rs`, update those measurements deliberately and say so.
