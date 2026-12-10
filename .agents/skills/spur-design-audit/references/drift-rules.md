# Design drift rules

| Category | Look for | Confirm before reporting |
| --- | --- | --- |
| Hidden bypass | A token used for the wrong role, such as `SPACE_XL` where a component measurement exists | A matching token exists. Equal values don't prove a role match |
| Hidden bypass | A `metrics.rs` constant that copies a token's value | The value is themed, not structural |
| Hidden bypass | A value hidden in a helper or a macro | The value is themed, and a matching token exists |
| Competing treatments | A control in `screens/` that `ui/` already has | The meaning and the states match |
| Competing treatments | A pattern built unlike its recipe, or two styles for one meaning | The difference isn't deliberate |
| Incomplete type | A step's size with another step's line height | Compare the whole style in the render |
| Incomplete type | A heading in a weight its peers don't share | Compare the peers in the render |
| State drift | A correct default but incorrect hover, pressed, selected, focus, or disabled states | The state exists, and the fix preserves its meaning |
| State drift | Two states merged, or one faked with opacity | The fix keeps both meanings |
| Appearance drift | Correct in light, incorrect in dark or Increase Contrast | Read the dark renders and `settings/contrast` |
| Appearance drift | A hover or a selection that barely shows | Judge it in the render. `tests/app/contrast.rs` measures only readability |
| Surface mismatch | A rule drawn with a child or a border where `p.hairline` belongs | Check the render at the shipping size |
| Surface mismatch | A child painted over a border, or a shadow built by hand | Check the render at the shipping size |
| Scope failure | A native surface expected to follow the theme | Check the render after a real token change |
| Frozen or invented tokens | An alias for a literal, or a parallel scale | A literal inside a token's definition isn't drift |
| Frozen or invented tokens | A design file's value copied instead of mapped to a role | The task didn't ask for that theme change |
| Composition | Text, badges, or chrome that add no information or action | Confirm against [Interface judgment](../../../../docs/agents/INTERFACE-JUDGMENT.md). Keep required labels and accessible names |
| Composition | A fact shown twice at equal emphasis | Confirm against [Interface judgment](../../../../docs/agents/INTERFACE-JUDGMENT.md) |

## Exceptions

- Structural measurements, such as column widths or window sizes, can be named numbers in a `metrics.rs` or `tokens/components.rs`.
- `0.0` and `1.0` aren't themed values.
- Geometry that Rune fixes in a `rune_kit` control is a known limit ([What a theme can't reach](../../../../docs/agents/DESIGN-TOKENS.md#what-a-theme-cant-reach)), not drift.
- Judge brand artwork and data encodings in context. Record the reason for each exception.

## Priority

- High: a shared failure makes controls or states unusable or unreadable.
- Medium: repeated overrides or divergent controls stop the theme from applying consistently.
- Low: one isolated discrepancy with a clear mapping.

Within a level, prefer a shared definition or control whose fix affects the most screens.
