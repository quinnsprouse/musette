use super::{
    MAX_HR_FIELD, State, THRESHOLD_HR_FIELD, floor_field, metrics,
    parts::{self, Choices, Unit},
    pick_heart_from, typed_floor, typed_max_hr, typed_threshold_hr,
    zones::span,
};
use crate::{
    app::{self, ESTIMATED_MAX_HR, HEART_ZONES_FROM, HeartFrom},
    tokens::{self, SettingsInk},
    ui::label,
};
use rune::{Color, El, col, el, row};
use spur_core::zone::{BpmRange, HrZone, HrZones, MAX_HEART_RATE, MIN_HEART_RATE};

fn from_row(from: HeartFrom, ink: SettingsInk) -> El {
    let cells = HeartFrom::ALL.into_iter().enumerate().map(|(index, way)| {
        let key = format!("heart-from-{index}");
        parts::choice(Choices::Segments, key, way.label(), way == from, ink)
            .on_press(move |s: &mut app::State| pick_heart_from(s, way))
    });
    parts::line(metrics::ROW, metrics::PANEL_PAD_CONTROL)
        .child(parts::name("Zones from", ink))
        .child(parts::choices(Choices::Segments, "Zones from", cells, ink))
}

// why: "Z2" in the text colour and "Steady" in the note's, as one name.
fn zone_name(zone: HrZone, ink: SettingsInk) -> El {
    row()
        .gap(metrics::VALUE_GAP)
        .a11y_hidden()
        .child(label(
            zone.label(),
            tokens::TEXT_XL,
            tokens::WEIGHT_BOLD,
            ink.text,
        ))
        .child(label(
            zone.name(),
            tokens::TEXT_XL,
            tokens::WEIGHT_MEDIUM,
            ink.secondary,
        ))
}

fn bar(width: Option<f32>, grey: Color) -> El {
    let bar = el()
        .h(metrics::SCALE_BAR)
        .radius(metrics::SCALE_RADIUS)
        .fill(grey);
    match width {
        Some(width) => bar.w(width),
        None => bar.w_full(),
    }
}

// why: Z1 has no floor of its own, so it is said as what sits under Z2.
fn reach(zone: HrZone, range: BpmRange) -> String {
    if zone == HrZone::Z1
        && let Some(high) = range.high
    {
        return format!("under {}", high.saturating_add(1));
    }
    span(range.low, range.high, "")
}

// why: the five zones as one grey scale, lighter as they get harder, each over its name and its beats a minute.
fn scale(zones: HrZones, ink: SettingsInk) -> El {
    let columns = HrZone::ALL
        .into_iter()
        .zip(ink.scale)
        .enumerate()
        .map(|(index, (zone, grey))| {
            let reach = reach(zone, zones.range(zone));
            let words = col()
                .child(zone_name(zone, ink))
                .child(parts::note(reach.clone(), ink));
            col()
                .key(format!("heart-zone-{index}"))
                .role("group")
                .label(format!("{} {}, {reach} bpm", zone.label(), zone.name()))
                .w(0.0)
                .grow(1.0)
                .gap(metrics::SCALE_TEXT_GAP)
                .child(bar(None, grey))
                .child(words)
        });
    row()
        .w_full()
        .pt(metrics::SCALE_PAD_TOP)
        .px(metrics::PANEL_PAD)
        .pb(metrics::PANEL_PAD)
        .gap(metrics::SCALE_GAP)
        .children(columns)
}

// why: with no number typed there are no zones to draw, so the row says what would bring them.
fn waiting(words: &str, ink: SettingsInk) -> El {
    parts::line(metrics::ROW, metrics::PANEL_PAD).child(label(
        words,
        tokens::TEXT_SETTINGS_NOTE,
        tokens::WEIGHT_MEDIUM,
        ink.secondary,
    ))
}

fn estimated(s: &app::State) -> bool {
    s.preferences.get(HEART_ZONES_FROM) == HeartFrom::MaxHeartRate
        && s.preferences.get(app::MAX_HR).is_none()
}

fn estimate() -> String {
    format!("using {ESTIMATED_MAX_HR} until you enter yours")
}

// why: the field's spoken name carries the note beside it, which is drawn for the eye only.
fn max_name(s: &app::State) -> &'static str {
    if estimated(s) {
        "Max heart rate, an estimate is in use until you enter yours"
    } else {
        "Max heart rate"
    }
}

fn one_number(s: &app::State, from: HeartFrom, ink: SettingsInk) -> El {
    let settings = &s.screens.settings;
    let (name, field) = if from == HeartFrom::Threshold {
        let text = settings.threshold_hr_text();
        let field = parts::number_field(THRESHOLD_HR_FIELD, text, "Threshold heart rate", Unit::Bpm, ink)
            .on_edit(|s: &mut app::State| s.screens.settings.threshold_hr_field())
            .on_input_change(|s: &mut app::State, _| typed_threshold_hr(s));
        ("Threshold heart rate", field)
    } else {
        let text = settings.max_hr_text();
        let field = parts::number_field(MAX_HR_FIELD, text, max_name(s), Unit::Bpm, ink)
            .on_edit(|s: &mut app::State| s.screens.settings.max_hr_field())
            .on_input_change(|s: &mut app::State, _| typed_max_hr(s));
        ("Max heart rate", field)
    };
    // why: with no maximum typed the zones below stand on the estimate, so the row says which number they use and how to replace it.
    let note = estimated(s).then(|| parts::note(estimate(), ink));
    parts::line(metrics::ROW, metrics::PANEL_PAD_CONTROL)
        .child(parts::name(name, ink))
        .children(note)
        .child(field)
}

fn floor_row(settings: &State, index: usize, zone: HrZone, grey: Color, ink: SettingsInk) -> El {
    let swatch = bar(Some(metrics::SWATCH), grey);
    let line = parts::line(metrics::FLOOR_ROW, metrics::PANEL_PAD_CONTROL)
        .child(swatch)
        .child(zone_name(zone, ink).grow(1.0).min_w(0.0));
    let Some(text) = index
        .checked_sub(1)
        .and_then(|floor| settings.floors_text().get(floor))
    else {
        let under = settings.typed_floors().map(|[z2, ..]| z2);
        let words = under.map_or_else(|| "under Z2".to_owned(), |z2| format!("under {z2} bpm"));
        return line.child(label(
            words,
            tokens::TEXT_XL,
            tokens::WEIGHT_MEDIUM,
            ink.secondary,
        ));
    };
    let floor = index.saturating_sub(1);
    let name = format!("{} {} starts at", zone.label(), zone.name());
    let field = parts::number_field(&floor_field(floor), text, &name, Unit::Bpm, ink)
        .on_edit(move |s: &mut app::State| s.screens.settings.floor_field(floor))
        .on_input_change(|s: &mut app::State, _| typed_floor(s));
    line.child(parts::note("from", ink)).child(field)
}

fn custom(settings: &State, ink: SettingsInk) -> Vec<El> {
    HrZone::ALL
        .into_iter()
        .zip(ink.scale)
        .enumerate()
        .map(|(index, (zone, grey))| floor_row(settings, index, zone, grey, ink))
        .collect()
}

// why: a number that was typed and refused gets a message; an empty field is only waiting.
fn problem(s: &app::State, from: HeartFrom) -> Option<String> {
    let settings = &s.screens.settings;
    let one = format!("Enter a whole number from {MIN_HEART_RATE} to {MAX_HEART_RATE} bpm.");
    let empty = |text: &rune::TextEdit| text.text.trim().is_empty();
    match from {
        HeartFrom::MaxHeartRate => {
            (settings.typed_max_hr().is_none() && !empty(settings.max_hr_text())).then_some(one)
        }
        HeartFrom::Threshold => (settings.typed_threshold_hr().is_none()
            && !empty(settings.threshold_hr_text()))
        .then_some(one),
        HeartFrom::Custom => settings.typed_floors().is_none().then(|| {
            format!(
                "Enter each zone's start from {MIN_HEART_RATE} to {MAX_HEART_RATE} bpm, in increasing order."
            )
        }),
    }
}

pub(super) fn heart_rate(s: &app::State, ink: SettingsInk) -> El {
    let from = s.preferences.get(HEART_ZONES_FROM);
    let mut rows = vec![from_row(from, ink)];
    if from == HeartFrom::Custom {
        rows.extend(custom(&s.screens.settings, ink));
    } else {
        rows.push(one_number(s, from, ink));
        rows.push(match app::heart_zones(&s.preferences) {
            Some(zones) => scale(zones, ink),
            None => waiting("Enter your threshold heart rate to see your zones.", ink),
        });
    }
    let problem = problem(s, from).map(|text| parts::message(text, ink));
    parts::section(
        "Heart rate",
        "Shown beside your heart rate in the bar.",
        [parts::panel(rows, ink)].into_iter().chain(problem),
        ink,
    )
}
