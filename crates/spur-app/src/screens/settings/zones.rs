use super::{
    FTP_FIELD, MAX_HR_FIELD, State, THRESHOLD_HR_FIELD, TypedFtp, floor_field, metrics,
    pick_heart_from, typed_floor, typed_ftp, typed_max_hr, typed_threshold_hr,
};
use crate::{
    app::{self, HEART_ZONES_FROM, HeartFrom},
    tokens::{self, Palette},
    ui::{self, label},
};
use rune::{Align, El, TextEdit, col, row};
use spur_core::zone::{
    BpmRange, HrZone, HrZones, MAX_FTP, MAX_HEART_RATE, MIN_FTP, MIN_HEART_RATE, PowerZone,
    WattRange,
};

fn range_row(key: String, name: String, middle: Option<String>, end: String, p: Palette) -> El {
    let text = |value: String, color| label(value, tokens::TEXT_M, tokens::WEIGHT_REGULAR, color);
    row()
        .key(key)
        .role("group")
        .label(format!(
            "{name}, {}{end}",
            middle.as_ref().map_or(String::new(), |m| format!("{m}, "))
        ))
        .w_full()
        .h(metrics::RANGE_ROW)
        .items_center()
        .child(text(name, p.text).grow(1.0).min_w(0.0).a11y_hidden())
        .children(middle.map(|middle| {
            text(middle, p.secondary)
                .w(metrics::COLUMN_PERCENT)
                .align(Align::End)
                .a11y_hidden()
        }))
        .child(
            text(end, p.text)
                .w(metrics::COLUMN_RANGE)
                .align(Align::End)
                .a11y_hidden(),
        )
}

fn span(low: u32, high: Option<u32>, unit: &str) -> String {
    match (low, high) {
        (0, Some(high)) => format!("up to {high}{unit}"),
        (low, Some(high)) => format!("{low} to {high}{unit}"),
        (low, None) => format!("{low}{unit} and up"),
    }
}

fn power_row(zone: PowerZone, index: usize, ftp: spur_core::zone::Ftp, p: Palette) -> El {
    let percent = match zone.top_percent() {
        Some(top) => span(zone.bottom_percent(), Some(top), "%"),
        None => format!("over {}%", zone.bottom_percent().saturating_sub(1)),
    };
    let WattRange { low, high } = zone.watts(ftp);
    range_row(
        format!("power-zone-{index}"),
        zone.name().into(),
        Some(percent),
        span(low, high, " W"),
        p,
    )
}

fn number_field(key: &str, text: &TextEdit, name: &str, edit: ui::Edit, p: Palette) -> El {
    ui::text_field(key, text, name, edit, p).w(metrics::NUMBER_FIELD)
}

fn problem(shown: bool, message: String, p: Palette) -> Option<El> {
    shown.then(|| ui::field_message(message, p).w(tokens::FORM))
}

// why: the rider is told where the FTP in use came from, and how to change that, in the one line under its name.
fn ftp_detail(preferences: &app::Preferences) -> String {
    if app::own_ftp(preferences).is_some() {
        return "Your own. Clear the field and Musette works it out from Zwift.".to_owned();
    }
    match app::learned_ftp(preferences) {
        Some(ftp) => format!(
            "Automatic: {} W, from the targets Zwift sets. Type your own to use that instead.",
            ftp.watts()
        ),
        None => format!(
            "Automatic. Musette works it out when Zwift sets a target, and uses {} W until then.",
            app::ftp(preferences).watts()
        ),
    }
}

pub(super) fn power(s: &app::State, p: Palette) -> El {
    let settings = &s.screens.settings;
    let ftp = app::ftp(&s.preferences);
    let edit = ui::edit(|s: &mut app::State| s.screens.settings.ftp_field());
    // why: an empty field is the usual one, so it says what empty means.
    let field = number_field(FTP_FIELD, settings.ftp_text(), "FTP in watts", edit, p)
        .placeholder("Automatic", p.muted)
        .on_input_change(|s: &mut app::State, _| typed_ftp(s));
    let wrong = settings.typed_ftp() == TypedFtp::Wrong;
    let detail = ftp_detail(&s.preferences);
    let rows = PowerZone::ALL
        .into_iter()
        .enumerate()
        .map(|(index, zone)| power_row(zone, index, ftp, p));
    col()
        .gap(tokens::SPACE_XL)
        .child(ui::form_group(
            [ui::form_row(
                "FTP",
                Some(&detail),
                field,
                p,
            )],
            p,
        ))
        .children(problem(
            wrong,
            format!(
                "Type whole watts from {MIN_FTP} to {MAX_FTP}, or clear the field. Zones use {} W until then.",
                ftp.watts()
            ),
            p,
        ))
        .child(ui::form_group(rows, p))
}

fn heart_rows(zones: HrZones, p: Palette) -> Vec<El> {
    HrZone::ALL
        .into_iter()
        .enumerate()
        .map(|(index, zone)| {
            let BpmRange { low, high } = zones.range(zone);
            let name = format!("{} {}", zone.label(), zone.name());
            range_row(
                format!("heart-zone-{index}"),
                name,
                None,
                span(low, high, " bpm"),
                p,
            )
        })
        .collect()
}

fn floors(settings: &State, p: Palette) -> Vec<El> {
    settings
        .floors_text()
        .iter()
        .enumerate()
        .map(|(index, text)| {
            let zone = HrZone::ALL
                .get(index.saturating_add(1))
                .copied()
                .unwrap_or(HrZone::Z5);
            let name = format!("{} {} starts at", zone.label(), zone.name());
            let edit = ui::edit(move |s: &mut app::State| s.screens.settings.floor_field(index));
            let field = number_field(&floor_field(index), text, &name, edit, p)
                .on_input_change(|s: &mut app::State, _| typed_floor(s));
            ui::form_row(&name, None, field, p)
        })
        .collect()
}

fn method(s: &app::State, from: HeartFrom, p: Palette) -> (Vec<El>, bool) {
    let settings = &s.screens.settings;
    match from {
        HeartFrom::MaxHeartRate => {
            let edit = ui::edit(|s: &mut app::State| s.screens.settings.max_hr_field());
            let field = number_field(
                MAX_HR_FIELD,
                settings.max_hr_text(),
                "Max heart rate",
                edit,
                p,
            )
            .on_input_change(|s: &mut app::State, _| typed_max_hr(s));
            let row = ui::form_row("Max heart rate", Some("Beats a minute."), field, p);
            (vec![row], settings.typed_max_hr().is_none())
        }
        HeartFrom::Threshold => {
            let edit = ui::edit(|s: &mut app::State| s.screens.settings.threshold_hr_field());
            let field = number_field(
                THRESHOLD_HR_FIELD,
                settings.threshold_hr_text(),
                "Threshold heart rate",
                edit,
                p,
            )
            .on_input_change(|s: &mut app::State, _| typed_threshold_hr(s));
            let row = ui::form_row("Threshold heart rate", Some("Beats a minute."), field, p);
            (vec![row], settings.typed_threshold_hr().is_none())
        }
        HeartFrom::Custom => (floors(settings, p), settings.typed_floors().is_none()),
    }
}

pub(super) fn heart_rate(s: &app::State, p: Palette) -> El {
    let from = s.preferences.get(HEART_ZONES_FROM);
    let picker = ui::picker(
        "heart-zones-from",
        "Zones from",
        ui::Options {
            all: &HeartFrom::ALL,
            title: HeartFrom::label,
        },
        from,
        |s: &mut app::State, from| pick_heart_from(s, from),
        p,
    );
    let (fields, wrong) = method(s, from, p);
    let mut rows = vec![ui::form_row("Zones from", None, picker, p)];
    rows.extend(fields);
    let message = match from {
        HeartFrom::MaxHeartRate | HeartFrom::Threshold => {
            format!("Type whole beats a minute from {MIN_HEART_RATE} to {MAX_HEART_RATE}.")
        }
        HeartFrom::Custom => format!(
            "Type each zone's start from {MIN_HEART_RATE} to {MAX_HEART_RATE}, each above the last."
        ),
    };
    let zones = app::heart_zones(&s.preferences);
    col()
        .gap(tokens::SPACE_XL)
        .child(ui::form_group(rows, p))
        .children(problem(wrong, message, p))
        .children(zones.map(|zones| ui::form_group(heart_rows(zones, p), p)))
}
