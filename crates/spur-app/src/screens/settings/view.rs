use super::{Section, State, overlay, zones};
use crate::{
    app::{self, APPEARANCE, Appearance, Screen},
    tokens::{self, Palette},
    ui::{self, NavKind, Sidebar, icons},
};
use rune::{El, Icon, ScrollSpec, col, el, icon};

fn section_icon(section: Section) -> &'static Icon {
    match section {
        Section::General => &icons::SETTINGS,
        Section::Overlay => &icons::LAYERS,
        Section::Power => &icons::BOLT,
        Section::HeartRate => &icons::HEART,
    }
}

// why: Settings is the whole window, so its title band holds only the traffic lights: there is nowhere to go back to and no reason to hide the sections. An available update sits alone at the foot of the sidebar, apart from the sections, so it reads as news about the app and not as a place to go.
fn sidebar(s: &State, update: &app::update::State, p: Palette) -> Sidebar {
    let update = app::update::sidebar(update, p).map(|row| row.h(tokens::FOOTER_ROW));
    let sections = ui::tablist(
        col(),
        Section::ALL
            .into_iter()
            .enumerate()
            .map(|(index, section)| {
                let selected = s.section == section;
                let glyph = icon(section_icon(section), tokens::ICON_M).color(if selected {
                    p.text
                } else {
                    p.icon
                });
                let press =
                    ui::press(move |s: &mut app::State| s.screens.settings.section = section);
                ui::nav_row(
                    format!("section-{index}"),
                    section.label(),
                    glyph,
                    None,
                    NavKind::Tab { selected, press },
                    p,
                )
            }),
    );
    let top = [
        ui::title_band([]),
        ui::sidebar_title(State::TITLE, None, p),
        sections,
        el().grow(1.0),
    ];
    ui::sidebar(top.into_iter().chain(update))
}

fn header(s: &State, p: Palette) -> El {
    ui::header([ui::header_title(s.section.label(), p)], [], p)
}

fn general(s: &app::State, p: Palette) -> El {
    let appearance = ui::picker(
        "appearance",
        "Appearance",
        ui::Options {
            all: &Appearance::ALL,
            title: Appearance::label,
        },
        s.preferences.get(APPEARANCE),
        |s: &mut app::State, appearance| s.preferences.set(APPEARANCE, appearance),
        p,
    );
    // why: an accessory app has no app menu and the standard menus add no Quit, so this is the way out.
    let quit = ui::secondary_button(
        "quit",
        format!("Quit {}", crate::TITLE),
        ui::press_tx(|_: &mut app::State, tx| tx.quit()),
        p,
    );
    ui::form_group(
        [
            ui::form_row("Appearance", None, appearance, p),
            ui::form_row("Quit", Some("Closes the overlay and the app."), quit, p),
        ],
        p,
    )
}

pub(super) fn view(s: &app::State, p: Palette) -> El {
    let settings = &s.screens.settings;
    let content = match settings.section {
        Section::General => general(s, p),
        Section::Power => zones::power(s, p),
        Section::HeartRate => zones::heart_rate(s, p),
        Section::Overlay => overlay::overlay(s, p),
    };
    let page = col()
        .key("settings")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(tokens::SPACE_3XL)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(col().w_full().py(tokens::SPACE_3XL).child(content));
    ui::shell(
        sidebar(settings, &s.update, p),
        header(settings, p),
        page,
        p,
    )
}
