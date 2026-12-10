use super::State;
use crate::{
    app::{self, Route, Screen},
    tokens::Palette,
    ui::{self, Sidebar, icons},
};
use rune::{El, col};

fn sidebar(p: Palette) -> Sidebar {
    let home = format!("Back to {}", Route::HOME.title());
    let show = ui::press_tx(|s: &mut app::State, tx| app::show(s, Route::HOME, tx));
    let back = ui::icon_button("scaffold-screen-back", home, &icons::BACK, show, p);
    ui::sidebar([
        ui::title_band([back]),
        ui::sidebar_title(State::TITLE, None, p),
    ])
}

fn header(p: Palette) -> El {
    ui::header([ui::header_title(State::TITLE, p)], [], p)
}

pub(super) fn view(_: &app::State, p: Palette) -> El {
    let page = col()
        .key("scaffold-screen")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(ui::empty_state("Nothing here yet", None, [], p));
    ui::shell(sidebar(p), header(p), page, p)
}
