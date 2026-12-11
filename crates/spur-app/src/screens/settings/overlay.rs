use super::{metrics, parts, set_switch, smooth_power};
use crate::{
    app::{
        self, HEART_TAG, NUDGE, OPEN_BAR, POSITION, POWER_SHOWN, Position, Power, Switch,
        SwitchPref, ride::Control,
    },
    tokens::{self, SettingsInk},
    ui::{icons, label},
};
use rune::{El, col, el, icon, row};
use spur_core::ride::{
    BAR_AFTER_START_MS, BAR_BEFORE_END_MS, NUDGE_AFTER_MS, NUDGE_OFF_PERMILLE,
};

const MS_PER_SECOND: u64 = 1_000;
const PERMILLE_PER_PERCENT: u32 = 10;

// why: a white badge with a dark tick once Zwift is there, as the pill marks a finish; an empty ring until then.
fn mark(connected: bool, ink: SettingsInk) -> El {
    let badge = el()
        .size(metrics::STATUS_MARK, metrics::STATUS_MARK)
        .radius(metrics::STATUS_MARK_RADIUS)
        .a11y_hidden();
    if connected {
        badge
            .fill(ink.text)
            .child(icon(&icons::DONE_TICK, metrics::STATUS_MARK).color(ink.knob_on))
    } else {
        badge.border(tokens::SETTINGS_EDGE, ink.dim)
    }
}

fn status(s: &app::State, ink: SettingsInk) -> El {
    let status = &s.zwift;
    let words = col()
        .grow(1.0)
        .min_w(0.0)
        .a11y_hidden()
        .child(label(
            status.title.as_str(),
            tokens::TEXT_XL,
            tokens::WEIGHT_BOLD,
            ink.text,
        ))
        .child(parts::note(status.detail.as_str(), ink).truncate());
    let card = row()
        .key("zwift-status")
        .role("group")
        .label(format!("{}. {}", status.title, status.detail))
        .w_full()
        .px(metrics::PANEL_PAD)
        .py(metrics::STATUS_PAD)
        .gap(metrics::ROW_GAP)
        .items_center()
        .child(mark(status.connected, ink))
        .child(words);
    parts::panel([card], ink)
}

// why: a small screen with the pill where the spot puts it: along the top or the foot, at the left, the middle or the right.
fn small_screen(position: Position, picked: bool, ink: SettingsInk) -> El {
    let pill = el()
        .size(metrics::SMALL_PILL.0, metrics::SMALL_PILL.1)
        .radius(metrics::SMALL_PILL_RADIUS)
        .fill(if picked { ink.text } else { ink.small_pill });
    let screen = col()
        .size(metrics::SMALL_SCREEN.0, metrics::SMALL_SCREEN.1)
        .px(metrics::SMALL_SCREEN_PAD.0)
        .py(metrics::SMALL_SCREEN_PAD.1)
        .radius(metrics::SMALL_SCREEN_RADIUS)
        .fill(ink.well)
        .border(tokens::BORDER_S, ink.well_edge)
        .a11y_hidden();
    let screen = match position {
        Position::TopLeft | Position::BottomLeft => screen.items_start(),
        Position::TopCentre => screen.items_center(),
        Position::TopRight | Position::BottomRight => screen.items_end(),
    };
    match position {
        Position::TopLeft | Position::TopCentre | Position::TopRight => screen.child(pill),
        Position::BottomLeft | Position::BottomRight => screen.justify_end().child(pill),
    }
}

fn spot(position: Position, index: usize, current: Position, ink: SettingsInk) -> El {
    let picked = position == current;
    let (weight, color) = if picked {
        (tokens::WEIGHT_BOLD, ink.text)
    } else {
        (tokens::WEIGHT_MEDIUM, ink.dim)
    };
    let card = col()
        .key(format!("position-{index}"))
        .role("radio")
        .label(position.label())
        .focusable(true)
        .focus_selected(picked)
        .focus_ring(tokens::SETTINGS_FOCUS, tokens::FOCUS_OFFSET, ink.text)
        .motion(tokens::MOTION_SMALL)
        .w(0.0)
        .grow(1.0)
        .items_center()
        .pt(metrics::CARD_PAD.0)
        .pb(metrics::CARD_PAD.1)
        .gap(metrics::CARD_GAP)
        .radius(metrics::PANEL_RADIUS)
        .child(small_screen(position, picked, ink))
        .child(label(position.label(), tokens::TEXT_XL, weight, color).a11y_hidden())
        .on_press(move |s: &mut app::State| app::set_position(s, position));
    if picked {
        card.fill(ink.card_picked)
            .border(tokens::SETTINGS_EDGE, ink.text)
    } else {
        card.fill(ink.panel)
            .border(tokens::BORDER_S, ink.line)
            .hover(ink.hover)
    }
}

// why: the five spots in one row, in the order the menu lists them: the three along the top, then the two corners at the foot.
fn positions(s: &app::State, ink: SettingsInk) -> El {
    let current = s.preferences.get(POSITION);
    let cards = Position::ALL
        .into_iter()
        .enumerate()
        .map(|(index, position)| spot(position, index, current, ink));
    let cards = row()
        .w_full()
        .gap(metrics::CARD_GAP)
        .role("radiogroup")
        .label("Position")
        .children(cards);
    parts::section(
        "Position",
        "You can also drag the pill.",
        [cards],
        ink,
    )
}

fn habit(s: &app::State, key: &str, title: &str, detail: &str, pref: SwitchPref, ink: SettingsInk) -> El {
    let on = pref.get(&s.preferences).is_on();
    let flipped = if on { Switch::Off } else { Switch::On };
    let switch = parts::switch(key, title, on, ink)
        .on_press(move |s: &mut app::State| set_switch(s, pref, flipped));
    parts::habit(title, detail, switch, ink)
}

fn smoothing(s: &app::State, ink: SettingsInk) -> El {
    let title = "Smooth power over 3 seconds";
    let smooth = s.preferences.get(POWER_SHOWN) == Power::ThreeSecond;
    let switch = parts::switch("smooth-power", title, smooth, ink)
        .on_press(move |s: &mut app::State| smooth_power(s, !smooth));
    parts::habit(
        title,
        "A rolling average instead of instant power",
        switch,
        ink,
    )
}

// why: the one switch macOS keeps, not the preferences: it shows what macOS last answered and asks macOS for each change. Where nothing can be asked, as in an unsigned run, it is drawn unavailable and its note says why.
fn login(s: &app::State, ink: SettingsInk) -> El {
    let title = app::login::TITLE;
    let on = s.login.is_on();
    let switch = if s.login.can_change() {
        parts::switch("open-at-login", title, on, ink)
            .on_press(move |s: &mut app::State| s.login.set(!on))
    } else {
        parts::switch_unavailable("open-at-login", title, ink)
    };
    parts::habit(title, s.login.note(), switch, ink)
}

fn shortcut(name: &str, control: Control, ink: SettingsInk) -> El {
    let keys = app::ride::keycaps(control);
    parts::line(metrics::SHORTCUT_ROW, metrics::PANEL_PAD)
        .role("group")
        .label(format!("{name}, {}", keys.join(" ")))
        .child(parts::name(name, ink))
        .child(parts::keycaps(keys, ink))
}

fn habits(s: &app::State, ink: SettingsInk) -> El {
    let bar = format!(
        "The last {} seconds, and the first {} of the next",
        BAR_BEFORE_END_MS / MS_PER_SECOND,
        BAR_AFTER_START_MS / MS_PER_SECOND
    );
    let nudge = format!(
        "More than {}% off for {} seconds",
        NUDGE_OFF_PERMILLE / PERMILLE_PER_PERCENT,
        NUDGE_AFTER_MS / MS_PER_SECOND
    );
    let switches = parts::panel(
        [
            habit(s, "open-bar", "Open the bar around each new block", &bar, OPEN_BAR, ink),
            habit(s, "nudge", "Nudge when you drift off target", &nudge, NUDGE, ink),
            habit(
                s,
                "heart-tag",
                "Show heart-rate zone in the bar",
                "Z1 to Z5 beside your heart rate",
                HEART_TAG,
                ink,
            ),
            smoothing(s, ink),
        ],
        ink,
    );
    let shortcuts = parts::panel(
        [
            shortcut("Open or close the bar", Control::Bar, ink),
            shortcut("Hide or show the overlay", Control::Overlay, ink),
        ],
        ink,
    );
    parts::section(
        "Habits",
        "",
        [switches, shortcuts, parts::panel([login(s, ink)], ink)],
        ink,
    )
}

pub(super) fn overlay(s: &app::State, ink: SettingsInk) -> Vec<El> {
    vec![status(s, ink), positions(s, ink), habits(s, ink)]
}
