# Spur agent guide

Spur is a starter kit for macOS 26+ desktop apps in Rust and the Rune UI framework.

## One loop

1. Edit.
2. Run `cargo xtask look` and review the PNGs and findings in `.scratch/look/`.
3. Run `cargo xtask check` and fix what it reports.
4. After a change that can affect performance, run `cargo xtask perf --check`. After a change to the overlay, also run `cargo xtask ride --check`, which puts the pill on screen for a minute.

## Where to start

[Architecture](docs/agents/ARCHITECTURE.md) shows where the code lives. Copy the nearest recipe in `crates/spur-app/src/recipes/` or an existing screen, and follow its approach. Create a screen with `cargo xtask new screen <name>`.

| Task | Skill |
| --- | --- |
| Add a screen or replace the demo | [spur-screen](.agents/skills/spur-screen/SKILL.md) |
| Build or change UI | [spur-ui](.agents/skills/spur-ui/SKILL.md) |
| Change the look, brand, fonts, or density | [spur-theme](.agents/skills/spur-theme/SKILL.md) |
| Review for design drift | [spur-design-audit](.agents/skills/spur-design-audit/SKILL.md) |

## Rules

- Sort, filter, and search a screen's data in a job that its service starts, never in `view` or a handler.
- Limit every collection a person can grow and every disk or server read with a named constant beside it.
- Put failures that require user action in the screen's state and UI, with a way to retry. `crate::log` is for developers.
- Never raise a performance ceiling to hide a regression. For a required dependency, you may [recalibrate](docs/agents/PERFORMANCE.md#binary-size) the binary ceilings.
- Put temporary files in `.scratch/`, which Git ignores.

Checks, tests, and hooks enforce the rest. Policy rejections name a rule from the [rule table](docs/agents/GUARDRAILS.md#source-policy) and a file to copy.

Stage what you want to keep before `cargo xtask check:ci`. It checks [a fresh copy](docs/agents/TESTING.md#a-fresh-copy) of the index. `cargo xtask native` takes over the pointer and keyboard to check a real window, and `cargo xtask bundle` makes a signed app, a zip, and a disk image. Run either only when the person asks for it or agrees to it.

Guides: [Rune](docs/agents/RUNE.md), [Testing](docs/agents/TESTING.md), [Guardrails](docs/agents/GUARDRAILS.md), [Design tokens](docs/agents/DESIGN-TOKENS.md), [Interface judgment](docs/agents/INTERFACE-JUDGMENT.md), [Performance](docs/agents/PERFORMANCE.md), [Shipping](docs/agents/SHIPPING.md), [Assets](docs/agents/ASSETS.md).
