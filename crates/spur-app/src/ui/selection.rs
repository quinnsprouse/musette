use super::press::{Press, press};
use rune::{Key, KeyEvent, Tx};

const PAGE_LINES: usize = 12;

// why: a list is one column; a grid moves by its columns on Up and Down and by one on Left and Right. A page is lines, not rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    pub rows: usize,
    pub columns: usize,
    pub page: usize,
}

impl Shape {
    pub fn list(rows: usize) -> Shape {
        Shape {
            rows,
            columns: 1,
            page: PAGE_LINES,
        }
    }
}

// why: what a list that selects says once: its items' keys, which name the table's active item; its rows' keys, which `RowKeys::of` keys the table's rows with and a key reveals; and which item is selected.
pub trait Selection {
    fn shape(&self) -> Shape;
    fn item_key(&self, index: usize) -> String;
    fn is_selected(&self, index: usize) -> bool;
    fn select_index(&mut self, index: usize);
    fn clear_selection(&mut self);

    // why: a list's rows are its items; a grid's rows are lines of `columns` items, which it keys itself.
    fn row_key(&self, row: usize) -> String {
        self.item_key(row)
    }

    fn selected_index(&self) -> Option<usize> {
        (0..self.shape().rows).position(|index| self.is_selected(index))
    }

    fn reveal_key(&self, index: usize) -> String {
        let columns = self.shape().columns;
        self.row_key(index.checked_div(columns).unwrap_or(index))
    }
}

// why: one item of a Selection as its row or card draws it: its key, whether it is selected and the press that selects it.
pub struct Item {
    pub(super) key: String,
    pub(super) selected: bool,
    pub(super) press: Press,
}

// why: rows can move between the frame that drew them and a press, so the press selects the item by the key it drew, wherever that item is now.
fn select_keyed<T: Selection>(list: &mut T, index: usize, key: &str) {
    let mut candidates = std::iter::once(index).chain(0..list.shape().rows);
    if let Some(found) = candidates.find(|candidate| list.item_key(*candidate) == key) {
        list.select_index(found);
    }
}

// why: `within` finds the list in the state a press changes, which is the window's state when the list belongs to a screen.
pub fn item<S: 'static, T: Selection + 'static>(
    list: &T,
    index: usize,
    within: fn(&mut S) -> &mut T,
) -> Item {
    let key = list.item_key(index);
    let drawn = key.clone();
    Item {
        key,
        selected: list.is_selected(index),
        press: press(move |s: &mut S| select_keyed(within(s), index, &drawn)),
    }
}

fn moved(key: &Key, current: Option<usize>, shape: Shape) -> Option<usize> {
    let last = shape.rows.checked_sub(1)?;
    let grid = shape.columns > 1;
    let page = shape.page.saturating_mul(shape.columns);
    let forward = |step: usize| current.map_or(0, |row| row.saturating_add(step).min(last));
    let backward = |step: usize| current.map_or(0, |row| row.saturating_sub(step));
    let moves = [
        (Key::Home, Some(0)),
        (Key::End, Some(last)),
        (Key::Down, Some(forward(shape.columns))),
        (Key::Up, Some(backward(shape.columns))),
        (Key::Right, grid.then(|| forward(1))),
        (Key::Left, grid.then(|| backward(1))),
        (Key::PageDown, Some(forward(page))),
        (Key::PageUp, Some(backward(page))),
    ];
    moves
        .into_iter()
        .find(|(candidate, _)| candidate == key)
        .and_then(|(_, row)| row)
}

// why: every list's keyboard model, so a new list can't miss a key.
pub fn list_key<S: Selection>(s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
    if event.key == Key::Escape && s.selected_index().is_some() {
        s.clear_selection();
        return true;
    }
    let Some(row) = moved(&event.key, s.selected_index(), s.shape()) else {
        return false;
    };
    s.select_index(row);
    tx.scroll_into_view(s.reveal_key(row));
    tx.instant();
    true
}
