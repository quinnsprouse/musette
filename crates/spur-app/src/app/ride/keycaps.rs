use super::menu::{CHORDS, Control};

// why: a control's chord as the keys a keyboard shows, one a cap: "ctrl+alt+b" is ⌃, ⌥ and B.
pub fn keycaps(control: Control) -> Vec<String> {
    let chord = CHORDS
        .iter()
        .find(|(held, _, _)| *held == control)
        .map_or("", |(_, chord, _)| chord);
    chord
        .split('+')
        .filter(|key| !key.is_empty())
        .map(|key| match key {
            "ctrl" => "\u{2303}".to_owned(),
            "alt" => "\u{2325}".to_owned(),
            "shift" => "\u{21E7}".to_owned(),
            "cmd" => "\u{2318}".to_owned(),
            "right" => "\u{2192}".to_owned(),
            "left" => "\u{2190}".to_owned(),
            "enter" => "\u{21A9}".to_owned(),
            other => other.to_uppercase(),
        })
        .collect()
}
