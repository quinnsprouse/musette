use crate::tokens::Palette;
use rune::{Color, El, TextEdit, Tx};

type Wire = Box<dyn FnOnce(El) -> El>;

fn ink(available: bool, color: Color, p: Palette) -> Color {
    if available { color } else { p.disabled }
}

// why: one value says what pressing a control does and whether it can now, so its look and its handler can't disagree. An unavailable control gets no handler (docs/agents/RUNE.md#known-gaps-and-how-spur-handles-them).
#[must_use]
pub struct Press(Option<Wire>);

pub fn press<S: 'static>(run: impl Fn(&mut S) + 'static) -> Press {
    Press(Some(Box::new(move |control: El| control.on_press(run))))
}

pub fn press_tx<S: 'static>(run: impl Fn(&mut S, &mut Tx) + 'static) -> Press {
    Press(Some(Box::new(move |control: El| control.on_press_tx(run))))
}

impl Press {
    pub const OFF: Press = Press(None);

    pub fn when(self, available: bool) -> Press {
        if available { self } else { Press::OFF }
    }

    pub(super) fn is_available(&self) -> bool {
        self.0.is_some()
    }

    pub(super) fn ink(&self, color: Color, p: Palette) -> Color {
        ink(self.is_available(), color, p)
    }

    pub(super) fn wire(self, control: El) -> El {
        match self.0 {
            Some(wire) => wire(control),
            None => control.disabled(true),
        }
    }
}

// why: a field's typing, wired only while the field is available, as a press is (docs/agents/RUNE.md#known-gaps-and-how-spur-handles-them).
#[must_use]
pub struct Edit(Option<Wire>);

pub fn edit<S: 'static>(field: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static) -> Edit {
    Edit(Some(Box::new(move |control: El| control.on_edit(field))))
}

impl Edit {
    pub const OFF: Edit = Edit(None);

    pub fn when(self, available: bool) -> Edit {
        if available { self } else { Edit::OFF }
    }

    // why: the gallery draws an available field with no state to type into.
    pub(super) fn drawn() -> Edit {
        Edit(Some(Box::new(|control: El| control)))
    }

    pub(super) fn ink(&self, color: Color, p: Palette) -> Color {
        ink(self.0.is_some(), color, p)
    }

    pub(super) fn wire(self, control: El) -> El {
        match self.0 {
            Some(wire) => wire(control),
            None => control.disabled(true),
        }
    }
}
