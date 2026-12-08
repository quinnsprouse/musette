// why: the names in the app's source the linter keys on, each written once. xtask/tests/rules/table.rs fails unless each is a word in some rule's `shows`, which its example must contain, so renaming one in the app fails a test instead of silencing a rule.
pub(crate) const HANDLER_CALLS: [&str; 5] = ["press", "press_tx", "edit", "picker", "dialog"];
pub(crate) const ROW_CALLS: [&str; 1] = ["table_rows"];
pub(crate) const ROW_BUILDERS: [&str; 2] = ["table_row", "card"];
pub(crate) const VIEW: &str = "view";
pub(crate) const VIEW_TYPES: [&str; 1] = ["Sidebar"];
pub(crate) const WINDOW: [&str; 2] = ["shell", "title_band"];
pub(crate) const LOG: [&str; 2] = ["log", "event"];
pub(crate) const SCREEN_MACRO: &str = "screens";
pub(crate) const SCREENS_FIELD: &str = "screens";
pub(crate) const CORE_CRATE: &str = "spur_core";
pub(crate) const CORE_MACRO: &str = "listed";
