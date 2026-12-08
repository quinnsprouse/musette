---
name: spur-design-audit
description: Audit a Spur screen, feature, or change for design drift, one-off styling, missing states, and inconsistent controls. Confirm each issue in context and recommend the existing token or control. Fix issues only when asked.
---

Find failures to use the token system, with evidence from code and renders. Don't treat a different value as drift or fewer tokens as an improvement on their own. Change nothing unless repairs are requested.

## Establish the baseline

1. Set the scope. For a named change, review its diff and what uses it, not the whole app.
2. Read [Design tokens](../../../docs/agents/DESIGN-TOKENS.md), [Interface judgment](../../../docs/agents/INTERFACE-JUDGMENT.md) and `tokens/`. The current source holds the deliberate choices.
3. Run `cargo xtask look`. Read `design-tokens-*` for the system, the scene renders for each screen's states, and `recipes-*` for the patterns screens should match.
4. Use [the drift rules](references/drift-rules.md) to check what the Theme rules can't detect. The Theme rules already reject literal colors and metrics.

## Confirm before reporting

Before reporting a search match, trace it to what a person sees. Check its state and appearance, then confirm that an existing token or control preserves its meaning. Read the PNGs for visual issues. Group repeated symptoms by their shared cause.

## Report

List findings most severe first. For each, give `file:line`, the problem, the affected scene or story, the consequence, and the existing token or control to use. List theme gaps separately without inventing tokens. [Design tokens](../../../docs/agents/DESIGN-TOKENS.md#known-gaps) lists known gaps. No findings is a valid result. End with what you covered, what you didn't, and how you verified it.

When asked to fix, change the owning definition or shared control where possible. Preserve behavior and states. Run [the loop](../../../AGENTS.md#one-loop) again.
