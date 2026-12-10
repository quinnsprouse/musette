use super::{
    FTP_FIELD, follow_zwift, heart, metrics,
    parts::{self, Unit},
    typed_ftp,
};
use crate::{
    app,
    tokens::{self, SettingsInk},
    ui::label,
};
use rune::{Align, El, el, icon};
use spur_core::zone::{Effort, Ftp, MAX_FTP, MIN_FTP, PowerZone, WattRange};

pub(super) fn span(low: u32, high: Option<u32>, unit: &str) -> String {
    match (low, high) {
        (0, Some(high)) => format!("up to {high}{unit}"),
        (low, Some(high)) => format!("{low} to {high}{unit}"),
        (low, None) => format!("{low}{unit} and up"),
    }
}

// why: the zone's own icon, as the pill draws it for a block in that zone, so the list teaches what the pill will show.
fn zone_icon(zone: PowerZone) -> El {
    let layers = app::ride::effort_layers(Effort::Zone(zone))
        .into_iter()
        .map(|(glyph, colour)| {
            icon(glyph, metrics::ZONE_ICON)
                .color(colour)
                .absolute(0.0, 0.0)
        });
    el().size(metrics::ZONE_ICON, metrics::ZONE_ICON)
        .children(layers)
        .a11y_hidden()
}

fn zone_row(zone: PowerZone, index: usize, ftp: Ftp, ink: SettingsInk) -> El {
    let percent = match zone.top_percent() {
        Some(top) => span(zone.bottom_percent(), Some(top), "%"),
        None => format!("over {}%", zone.bottom_percent().saturating_sub(1)),
    };
    let WattRange { low, high } = zone.watts(ftp);
    let watts = span(low, high, " W");
    parts::line(metrics::ZONE_ROW, metrics::PANEL_PAD)
        .key(format!("power-zone-{index}"))
        .role("group")
        .label(format!("{}, {percent}, {watts}", zone.name()))
        .child(zone_icon(zone))
        .child(parts::name(zone.name(), ink))
        .child(
            parts::note(percent, ink)
                .w(metrics::COLUMN_PERCENT)
                .align(Align::End),
        )
        .child(
            label(watts, tokens::TEXT_XL, tokens::WEIGHT_BOLD, ink.text)
                .w(metrics::COLUMN_WATTS)
                .align(Align::End)
                .a11y_hidden(),
        )
}

// why: where the FTP in use came from, said beside it while Musette keeps it.
fn source(preferences: &app::Preferences) -> &'static str {
    if app::learned_ftp(preferences).is_some() {
        "from Zwift"
    } else {
        "until Zwift sets a target"
    }
}

fn ftp_row(s: &app::State, ftp: Ftp, ink: SettingsInk) -> El {
    let settings = &s.screens.settings;
    if settings.follows_zwift() {
        let source = source(&s.preferences);
        return parts::line(metrics::ROW, metrics::PANEL_PAD)
            .key("ftp-shown")
            .role("group")
            .label(format!("FTP, {} W, {source}", ftp.watts()))
            .child(parts::name("FTP", ink))
            .child(parts::note(source, ink))
            .child(parts::value(ftp.watts(), Unit::Watts, ink));
    }
    let field = parts::number_field(
        FTP_FIELD,
        settings.ftp_text(),
        "FTP in watts",
        Unit::Watts,
        ink,
    )
    .on_edit(|s: &mut app::State| s.screens.settings.ftp_field())
    .on_input_change(|s: &mut app::State, _| typed_ftp(s));
    parts::line(metrics::ROW, metrics::PANEL_PAD_CONTROL)
        .child(parts::name("FTP", ink))
        .child(parts::note("your own", ink))
        .child(field)
}

fn follow_row(s: &app::State, ink: SettingsInk) -> El {
    let follows = s.screens.settings.follows_zwift();
    let switch = parts::switch("follow-zwift", "Keep in step with Zwift", follows, ink)
        .on_press(move |s: &mut app::State| follow_zwift(s, !follows));
    parts::line(metrics::ROW, metrics::PANEL_PAD)
        .child(parts::name("Keep in step with Zwift", ink))
        .child(switch)
}

fn power(s: &app::State, ink: SettingsInk) -> El {
    let settings = &s.screens.settings;
    let ftp = app::ftp(&s.preferences);
    let wrong = !settings.follows_zwift() && settings.typed_ftp().is_none();
    let problem = wrong.then(|| {
        parts::message(
            format!(
                "Type whole watts from {MIN_FTP} to {MAX_FTP}. Zones use {} W until then.",
                ftp.watts()
            ),
            ink,
        )
    });
    let rows = PowerZone::ALL
        .into_iter()
        .enumerate()
        .map(|(index, zone)| zone_row(zone, index, ftp, ink));
    let panels = [
        Some(parts::panel([ftp_row(s, ftp, ink), follow_row(s, ink)], ink)),
        problem,
        Some(parts::panel(rows, ink).key("power-zones")),
    ];
    parts::section(
        "Power",
        "Zones follow your FTP. A block's target picks its icon.",
        panels.into_iter().flatten(),
        ink,
    )
}

pub(super) fn zones(s: &app::State, ink: SettingsInk) -> Vec<El> {
    vec![power(s, ink), heart::heart_rate(s, ink)]
}
