use super::{FolderError, Source, State, detail, list, service};
use crate::{
    app::{self, Route, Screen},
    tokens::{self, Palette},
    ui::{self, NavKind, Sidebar, icons},
};
use rune::{El, col, el, icon, row};

fn toggle() -> ui::Press {
    ui::press(|s: &mut app::State| s.screens.workouts.toggle_sidebar())
}

fn settings(p: Palette) -> El {
    let open = ui::press_tx(|s: &mut app::State, tx| app::show(s, Route::Settings, tx));
    ui::nav_row(
        "open-settings",
        "Settings",
        icon(&icons::SETTINGS, tokens::ICON_M).color(p.icon),
        None,
        NavKind::Action(open),
        p,
    )
    .h(tokens::FOOTER_ROW)
}

// why: an available update sits with Settings as one group at the foot of the sidebar, each row the same height, so it reads as part of the app's own controls and not as a place to go.
fn footer(update: &app::update::State, p: Palette) -> El {
    let update = app::update::sidebar(update, p).map(|row| row.h(tokens::FOOTER_ROW));
    col().children(update).child(settings(p))
}

fn sidebar(s: &State, update: &app::update::State, p: Palette) -> Sidebar {
    if s.is_collapsed() {
        return Sidebar::hidden("Show sidebar", toggle(), p);
    }
    ui::sidebar([
        ui::title_band(ui::sidebar_toggle("Hide sidebar", toggle(), p)),
        ui::sidebar_title(crate::TITLE, None, p),
        el().grow(1.0),
        footer(update, p),
    ])
}

fn reload_button(key: &str, name: &str, s: &State, p: Palette) -> El {
    let reload = ui::press(|s: &mut app::State| service::reload(&mut s.screens.workouts));
    let idle = !matches!(s.source(), Source::Loading);
    ui::secondary_button(key, name, reload.when(idle), p)
}

// why: Reload sits in the header only beside a list; the other states offer their own way to look again.
fn header(s: &State, p: Palette) -> El {
    let listed = !s.entries().is_empty();
    let reload = listed.then(|| reload_button("reload", "Reload", s, p));
    ui::header([ui::header_title(State::TITLE, p)], reload, p)
}

fn failed(s: &State, error: FolderError, p: Palette) -> El {
    let (title, detail) = match error {
        FolderError::Missing => (
            "Couldn't find Zwift's workouts",
            "Musette looks in Documents, Zwift, Workouts. Open Zwift once on this Mac, then try again.",
        ),
        FolderError::Unreadable => (
            "Couldn't read Zwift's workouts",
            "Allow Musette to read your Documents folder in System Settings, Privacy & Security, then try again.",
        ),
    };
    let retry = reload_button("retry", "Try again", s, p);
    ui::empty_state(title, Some(detail), [retry], p)
}

fn content(s: &app::State, p: Palette) -> El {
    let workouts = &s.screens.workouts;
    match workouts.source() {
        Source::Loading => ui::empty_state("Looking for workouts…", None, [], p),
        Source::Failed(error) => failed(workouts, *error, p),
        Source::Ready(entries) if entries.is_empty() => ui::empty_state(
            "No workouts yet",
            Some(
                "Zwift keeps its own workouts packed away. In Zwift, copy a workout to a custom workout once, and it will appear here.",
            ),
            [reload_button("reload-empty", "Look again", workouts, p)],
            p,
        ),
        Source::Ready(_) => row()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .child(col().grow(1.0).min_w(0.0).h_full().child(list::view(s, p)))
            .child(detail::view(s, p)),
    }
}

pub(super) fn view(s: &app::State, p: Palette) -> El {
    let workouts = &s.screens.workouts;
    let page = col()
        .key("workouts")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(content(s, p));
    ui::shell(
        sidebar(workouts, &s.update, p),
        header(workouts, p),
        page,
        p,
    )
}
