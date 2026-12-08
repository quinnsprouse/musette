use super::{act, asking, click, has_text, open, press};
use crate::support::is_disabled;
use rune::Key;

#[test]
fn a_destructive_confirm_deletes_only_from_its_own_button() {
    let mut rt = open("Recipes/Confirm");
    let deleted = "The draft is deleted.";
    assert!(asking(&rt), "R asks");
    act(&mut rt, "cancel");
    assert!(!asking(&rt) && !has_text(&rt, deleted), "Cancel keeps it");
    click(&mut rt, "delete");
    assert!(asking(&rt));
    press(&mut rt, Key::Escape);
    assert!(!asking(&rt) && !has_text(&rt, deleted), "Escape keeps it");
    click(&mut rt, "delete");
    act(&mut rt, "confirm");
    assert!(!asking(&rt) && has_text(&rt, deleted), "Delete deletes");
    assert!(is_disabled(&rt, "delete"));
}
