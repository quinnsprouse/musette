use super::{Failure, Load, State, load};
use crate::{
    tokens::{self, Palette},
    ui::{self, Selection, Shape, Track},
};
use rune::{El, LiveRegion, col};

const TRACKS: [Track; 1] = [Track::Grow];
const TABLE: &str = "articles";

impl Selection for State {
    fn shape(&self) -> Shape {
        Shape::list(self.articles().len())
    }

    fn item_key(&self, index: usize) -> String {
        let article = self.articles().get(index);
        article.map_or_else(String::new, |article| format!("article-{}", article.id))
    }

    fn is_selected(&self, index: usize) -> bool {
        let article = self.articles().get(index);
        article.is_some_and(|article| self.selected == Some(article.id))
    }

    fn select_index(&mut self, index: usize) {
        if let Some(article) = self.articles().get(index) {
            self.selected = Some(article.id);
        }
    }

    fn clear_selection(&mut self) {
        self.selected = None;
    }
}

fn try_again(p: Palette) -> El {
    ui::secondary_button("try-again", "Try again", ui::press(load), p)
}

fn failed(failure: Failure, p: Palette) -> El {
    ui::empty_state(failure.title(), Some(&failure.message()), [try_again(p)], p)
        .live_region(LiveRegion::Polite)
}

fn article(s: &State, index: usize, p: Palette) -> El {
    let Some(article) = s.articles().get(index) else {
        return col();
    };
    let title = ui::title_cell(article.title.clone(), p);
    let item = ui::item(s, index, |s: &mut State| s);
    ui::table_row(article.title.clone(), &TRACKS, [title], Some(item), p)
}

// why: a story has no `keys.rs`, so the table takes the list keys itself; a screen passes them from `keys.rs`.
fn list(s: &State, p: Palette) -> El {
    let keys = ui::RowKeys::of(s, |s: &State| s);
    let rows = ui::table_rows(TABLE, keys, tokens::ROW, move |s: &State, index| {
        article(s, index, p)
    });
    ui::data_table(TABLE, "Articles", Some(s), None, rows, p)
        .tab_index(1)
        .on_key(ui::list_key::<State>)
}

pub(super) fn view(s: &State, p: Palette) -> El {
    let body = match &s.load {
        Load::Loading => ui::empty_state("Loading articles…", None, [], p),
        Load::Failed(failure) => failed(*failure, p),
        Load::Ready(articles) if articles.is_empty() => {
            ui::empty_state("No articles yet", None, [], p)
        }
        Load::Ready(_) => list(s, p),
    };
    // why: a failure already offers Try again; Reload while loading supersedes the request in flight.
    let reload = matches!(s.load, Load::Loading | Load::Ready(_))
        .then(|| ui::secondary_button("reload", "Reload", ui::press(load), p));
    let header = ui::header([ui::header_title("Articles", p)], reload, p);
    super::super::stage(p).child(header).child(body)
}
