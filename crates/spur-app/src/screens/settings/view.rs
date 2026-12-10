use super::{
    Tab, metrics, overlay,
    parts::{self, Choices},
    update, zones,
};
use crate::{
    app,
    tokens::{self, Contrast, SettingsInk},
};
use rune::{Chrome, El, ScrollSpec, col, el, row};

// why: the native lights keep AppKit's size, so they are centred in the band's height at the inset the board gives them.
pub const TRAFFIC_LIGHTS: (f32, f32) = (
    metrics::LIGHTS_LEFT,
    tokens::centred(metrics::BAND, Chrome::TRAFFIC_LIGHT),
);

fn tabs(current: Tab, ink: SettingsInk) -> El {
    let cells = Tab::ALL.into_iter().enumerate().map(|(index, tab)| {
        let key = format!("tab-{index}");
        parts::choice(Choices::Tabs, key, tab.label(), tab == current, ink)
            .on_press(move |s: &mut app::State| s.screens.settings.tab = tab)
    });
    parts::choices(Choices::Tabs, "Settings", cells, ink)
}

// why: news about the app, not a place to go, so it stands apart from the tabs at the band's end: a white chip, as the pill's own offer is. It opens the card that names the version, and gives way to it.
fn update_chip(s: &app::State, ink: SettingsInk) -> Option<El> {
    s.update.newer().filter(|_| !s.update.open)?;
    Some(
        parts::button("update-available", "Update available", true, ink)
            .on_press(|s: &mut app::State| s.update.reveal()),
    )
}

// why: the band holds the traffic lights, the two tabs in the middle of the window, and the update chip. Its two sides grow alike, so the tabs stay centred whatever stands beside them, and the whole band drags the window.
fn band(s: &app::State, ink: SettingsInk) -> El {
    let side = || el().w(0.0).grow(1.0);
    let end = row()
        .w(0.0)
        .grow(1.0)
        .justify_end()
        .children(update_chip(s, ink));
    row()
        .key("title-band")
        .w_full()
        .h(metrics::BAND)
        .px(metrics::BAND_SIDE)
        .items_center()
        .box_shadow(ink.underline())
        .window_drag()
        .child(side())
        .child(tabs(s.screens.settings.tab, ink))
        .child(end)
}

pub(super) fn view(s: &app::State) -> El {
    let ink = tokens::settings_ink(Contrast::from_increased(s.increase_contrast));
    let (key, sections) = match s.screens.settings.tab {
        Tab::Zones => ("zones", zones::zones(s, ink)),
        Tab::Overlay => ("overlay", overlay::overlay(s, ink)),
    };
    let column = col()
        .key("page")
        .w_full()
        .max_w(tokens::WINDOW.0)
        .pt(metrics::BODY_TOP)
        .px(metrics::BODY_SIDE)
        .pb(metrics::BODY_SIDE)
        .gap(metrics::BODY_GAP)
        .children(update::news(&s.update, ink))
        .children(sections);
    // why: each tab keeps its own place, so a tab opened after a long scroll starts at its top.
    let page = col()
        .key(key)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .items_center()
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(column);
    col()
        .key("settings")
        .w_full()
        .h_full()
        .fill(ink.window)
        .children([band(s, ink), page])
}
