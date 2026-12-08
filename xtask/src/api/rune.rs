// why: the names of Rune's API the linter keys on, each written once. xtask/tests/rules/rune.rs fails unless each is a word in the pinned Rune's source (one ending in `_` starts a word there), so a Rune upgrade that renames one fails a test instead of silencing a rule.
pub(crate) const HANDLER_PREFIX: &str = "on_";
pub(crate) const ROW_METHOD: &str = "virtual_rows";
pub(crate) const JOB_REQUESTS: [&str; 3] = ["request", "request_opt", "request_if_changed"];
pub(crate) const PREFS: [&str; 2] = ["rune", "prefs"];
pub(crate) const TOKENS: [&str; 2] = ["rune", "tok"];
pub(crate) const KIT: &str = "Kit";
pub(crate) const COLOR: &str = "Color";
pub(crate) const COLOR_CALLS: [&str; 2] = ["oklch", "oklcha"];
pub(crate) const HEX: &str = "hex";
pub(crate) const TEXT_STYLE: &str = "TextStyle";
pub(crate) const ELEMENT: &str = "El";
