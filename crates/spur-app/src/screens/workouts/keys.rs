use super::{row_key, service};
use crate::{
    app,
    ui::{self, Selection, Shape},
};
use rune::{KeyEvent, Tx};

// why: choosing a row saves the choice in the preferences, which only the window's state holds, so the list selects on that state and reads the screen inside it.
impl Selection for app::State {
    fn shape(&self) -> Shape {
        Shape::list(self.screens.workouts.entries().len())
    }

    fn item_key(&self, index: usize) -> String {
        row_key(index)
    }

    fn is_selected(&self, index: usize) -> bool {
        self.screens.workouts.chosen_index() == Some(index)
    }

    fn select_index(&mut self, index: usize) {
        service::choose(self, index);
    }

    fn clear_selection(&mut self) {
        service::clear(self);
    }
}

pub(super) fn within(s: &mut app::State) -> &mut app::State {
    s
}

pub(super) fn within_ref(s: &app::State) -> &app::State {
    s
}

pub(super) fn key(s: &mut app::State, event: &KeyEvent, tx: &mut Tx) -> bool {
    ui::list_key(s, event, tx)
}
