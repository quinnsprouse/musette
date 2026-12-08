---
name: spur-screen
description: Add a screen to Musette or replace its home screen. Use for new screens, routes, or top-level features.
---

To replace the home screen, follow [When you replace the home screen](../../../docs/agents/TESTING.md#when-you-replace-the-home-screen) as well as these steps.

1. Read [Architecture](../../../docs/agents/ARCHITECTURE.md) and [Interface judgment](../../../docs/agents/INTERFACE-JUDGMENT.md). Then read `screens/settings/` and the recipe closest to what you are building.
2. Model the domain in `spur-core` with real types: enums and ID newtypes, not bare integers or strings. Test them in `crates/spur-core/tests/`.
3. Run `cargo xtask new screen <name>` with a lower snake case name. Follow the steps it prints.
4. Build the view from `ui/` with [spur-ui](../spur-ui/SKILL.md). For a list, copy `Recipes/List` with its `Selection`, and pass the keys to `ui::list_key` from `keys.rs`. If the screen also has a text field, return `false` from `keys.rs` while `tx.focused()` names the field, so typing isn't taken for list keys ([Known gaps](../../../docs/agents/RUNE.md#known-gaps-and-how-spur-handles-them)).
5. If the screen loads or saves, follow [Reads and writes](../../../docs/agents/ARCHITECTURE.md#reads-and-writes). For server data, start from [Remote data](../../../docs/agents/ARCHITECTURE.md#remote-data).
6. Give the screen an action to open it, even if a sidebar entry also opens it. The sidebar can be hidden ([Actions and keys](../../../docs/agents/ARCHITECTURE.md#actions-and-keys)).
7. Add a scene for each reachable state: normal, selected, empty, error, loading, focus, modal, and filled to its bound ([rule 8](../../../docs/agents/ARCHITECTURE.md#rules-of-the-structure)).
8. Write a journey for each thing a person does. If the screen saves, add storage tests ([Writing tests](../../../docs/agents/TESTING.md#writing-tests)).
9. Run [the loop](../../../AGENTS.md#one-loop). If you changed text editing, window dragging or accessibility, `cargo xtask native` checks it in a real window. It takes over the pointer and keyboard, so ask the person before you run it. If you can't ask, don't run it, and say so when you hand off. Before you hand off, stage your files and run `cargo xtask check:ci`.
