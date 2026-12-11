use super::{metrics, parts};
use crate::{
    app::{
        self,
        update::{Failure, Load, State},
    },
    tokens::{self, SettingsInk},
    ui::{icons, label},
};
use rune::{El, Icon, LiveRegion, ScrollSpec, col, icon, row};

// why: the card's mark says how the check went before its words are read: a tick for up to date, an exclamation mark for a check that failed, the arrow while there is something to fetch.
fn mark(update: &State) -> &'static Icon {
    match update.load {
        Load::Current => &icons::UPDATE_DONE,
        Load::Failed(_) => &icons::UPDATE_PROBLEM,
        Load::Idle | Load::Checking | Load::Available | Load::Installing => &icons::UPDATE,
    }
}

fn title(update: &State) -> String {
    let newer = update.newer().filter(|_| update.load == Load::Available);
    match (&update.load, newer) {
        (Load::Available, Some(version)) => format!("Version {version} is available"),
        (Load::Installing, _) => match update.newer() {
            Some(version) => format!("Updating to version {version}…"),
            None => "Updating…".to_owned(),
        },
        (Load::Failed(failure), _) => failure.title().to_owned(),
        (Load::Current, _) => "You're up to date".to_owned(),
        (Load::Idle | Load::Checking | Load::Available, _) => "Checking for updates…".to_owned(),
    }
}

// why: what the release says of itself when it says anything; Update does all of the work, and the one thing the rider sees is the app closing and opening, so with no notes the card says that.
fn detail(update: &State) -> Option<String> {
    match update.load {
        Load::Failed(failure) => Some(failure.message().to_owned()),
        Load::Current => Some(format!("You're running version {}.", crate::VERSION)),
        Load::Available => {
            let release = update.available.as_ref()?;
            let notes = release.notes.trim();
            Some(if notes.is_empty() {
                format!("{} will install the update and reopen.", crate::TITLE)
            } else {
                notes.to_owned()
            })
        }
        Load::Installing => Some(format!("{} will reopen when it's done.", crate::TITLE)),
        Load::Idle | Load::Checking => None,
    }
}

fn later(name: &str, ink: SettingsInk) -> El {
    parts::button("update-later", name, false, ink).on_press(|s: &mut app::State| s.update.close())
}

// why: a browser that didn't open is asked again with the address the app already has. Any other failure was the check's, so the check runs again.
fn retry(failure: Failure, ink: SettingsInk) -> El {
    let button = parts::button("update-retry", "Try again", true, ink);
    if failure == Failure::Unopened {
        button.on_press(|s: &mut app::State| s.update.download())
    } else {
        button.on_press(|s: &mut app::State| s.update.check(true))
    }
}

fn actions(update: &State, ink: SettingsInk) -> Vec<El> {
    match update.load {
        Load::Available => vec![
            later("Later", ink),
            parts::button("update-install", "Update", true, ink).on_press(app::install_update),
        ],
        Load::Failed(failure) => vec![later("Close", ink), retry(failure, ink)],
        Load::Current => vec![later("OK", ink)],
        Load::Idle | Load::Checking => vec![later("Close", ink)],
        // why: nothing to press while it installs: the app is about to close and open again.
        Load::Installing => Vec::new(),
    }
}

// why: a release's notes are as long as its author made them, so they scroll inside a height the shortest window can hold, under the title they belong to.
fn notes(text: String, ink: SettingsInk) -> El {
    col()
        .key("update-notes")
        .w_full()
        .pl(metrics::STATUS_MARK + metrics::ROW_GAP)
        .max_h(metrics::NOTES_HEIGHT)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(
            label(
                text,
                tokens::TEXT_SETTINGS_NOTE,
                tokens::WEIGHT_MEDIUM,
                ink.secondary,
            )
            .w_full()
            .wrap(),
        )
}

// why: news of an update is a card at the top of the window, in the board's own panel, and not a dialog over it: the rider reads it and goes on, or presses Update, without anything to dismiss first.
pub(super) fn news(update: &State, ink: SettingsInk) -> Option<El> {
    if !update.open {
        return None;
    }
    let title = title(update);
    let head = row()
        .w_full()
        .gap(metrics::ROW_GAP)
        .items_center()
        .child(
            icon(mark(update), metrics::STATUS_MARK)
                .color(ink.text)
                .a11y_hidden(),
        )
        .child(
            label(
                title.as_str(),
                tokens::TEXT_XL,
                tokens::WEIGHT_BOLD,
                ink.text,
            )
            .grow(1.0)
            .min_w(0.0)
            .truncate()
            .a11y_hidden(),
        )
        .child(
            row()
                .gap(metrics::VALUE_GAP)
                .children(actions(update, ink)),
        );
    let card = col()
        .key("update-card")
        .role("group")
        .label(title)
        .live_region(LiveRegion::Polite)
        .w_full()
        .pl(metrics::PANEL_PAD)
        .pr(metrics::PANEL_PAD_CONTROL)
        .py(metrics::STATUS_PAD)
        .gap(metrics::NOTES_GAP)
        .child(head)
        .children(detail(update).map(|text| notes(text, ink)));
    Some(parts::panel([card], ink))
}
