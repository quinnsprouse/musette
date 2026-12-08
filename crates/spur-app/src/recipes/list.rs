use crate::{
    tokens::{self, Palette},
    ui::{self, Selection, Shape, Track},
};
use rune::{El, Story, row};

const ITEMS: usize = 500;
const TRACKS: [Track; 1] = [Track::Grow];
const TABLE: &str = "items";

pub struct State {
    items: Vec<String>,
    selected: Option<usize>,
}

impl State {
    fn new() -> State {
        State {
            items: (1..=ITEMS).map(|n| format!("Item {n}")).collect(),
            selected: None,
        }
    }
}

impl Selection for State {
    fn shape(&self) -> Shape {
        Shape::list(self.items.len())
    }

    fn item_key(&self, index: usize) -> String {
        format!("item-{index}")
    }

    fn is_selected(&self, index: usize) -> bool {
        self.selected == Some(index)
    }

    fn select_index(&mut self, index: usize) {
        self.selected = Some(index);
    }

    fn clear_selection(&mut self) {
        self.selected = None;
    }
}

fn item(s: &State, index: usize, p: Palette) -> El {
    let Some(name) = s.items.get(index) else {
        return row();
    };
    let item = ui::item(s, index, |s: &mut State| s);
    ui::table_row(
        name.clone(),
        &TRACKS,
        [ui::title_cell(name.clone(), p)],
        Some(item),
        p,
    )
}

fn view(s: &State, p: Palette) -> El {
    let rows = ui::table_rows(
        TABLE,
        ui::RowKeys::of(s, |s: &State| s),
        tokens::ROW,
        move |s: &State, index| item(s, index, p),
    );
    // why: a story has no `keys.rs`, so the table takes the list keys itself; a screen passes them from `keys.rs`.
    let table = ui::data_table(TABLE, "Items", Some(s), None, rows, p)
        .tab_index(1)
        .on_key(ui::list_key::<State>);
    super::stage(p).child(table)
}

pub fn story(name: &'static str) -> Story<State> {
    Story::new(name, State::new, |s, cx| view(s, super::palette(cx))).trigger(
        'r',
        "Select the third item",
        |s, _| s.selected = Some(2),
    )
}
