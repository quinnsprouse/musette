---
name: spur-ui
description: Build or change any Spur interface, even when the request doesn't mention design. Use for new screens, controls, states, and layout. Follow the token system, shared controls, and recipes.
---

Build an interface that works and matches the app. A UI request doesn't authorize a theme change. Use [spur-theme](../spur-theme/SKILL.md) for theme changes.

## Read first

1. Read [Design tokens](../../../docs/agents/DESIGN-TOKENS.md) and [Interface judgment](../../../docs/agents/INTERFACE-JUDGMENT.md).
2. Read the matching recipe from `recipes!` in `recipes/mod.rs` and try it in the [Playground](../../../docs/agents/RUNE.md#playground-scenes-and-headless-flags). Read the controls in `ui/` and a similar screen.

## Build

- Build from what exists, in the order [Using tokens](../../../docs/agents/DESIGN-TOKENS.md#using-tokens) gives. Add a control to `ui/` only when another screen could use it.
- When no token fits, report a [theme gap](../../../docs/agents/DESIGN-TOKENS.md#when-no-token-fits) and keep going.
- Supply a control's press handler as a `ui::Press` and a text field's typing handler as a `ui::Edit`. [Known gaps](../../../docs/agents/RUNE.md#known-gaps-and-how-spur-handles-them) explains why.
- Place failures as [Reads and writes](../../../docs/agents/ARCHITECTURE.md#reads-and-writes) describes. Show a failed create in its dialog, a failed load in place of the list, and other failed changes in `ui::notice`. Add no other banner, toast, or alert.
- Draw every state the interface can reach: hover, pressed, selected, focus, disabled, empty, loading, and error. A missing state is unfinished work.

## Finish

1. Add a scene for each new state, so `look`, the audit and the contrast test reach it.
2. If other screens will copy a pattern, make it a recipe with a line in `recipes!`, its module, and a test ([Writing tests](../../../docs/agents/TESTING.md#writing-tests)).
3. Run [the loop](../../../AGENTS.md#one-loop). Check the PNGs in light and dark at both sizes for alignment, truncation, rhythm, contrast, and anything that adds no information or action.
4. Report what you verified and how.
