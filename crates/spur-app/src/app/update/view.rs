use super::{Failure, Load, State};
use crate::{
    app,
    tokens::{self, Palette},
    ui,
};
use rune::{El, ScrollSpec, col, icon};

pub fn sidebar(s: &State, p: Palette) -> Option<El> {
    s.available.as_ref()?;
    // why: the row says one thing, that there is an update, and the dialog it opens names the version. Its glyph is the sidebar's only accent.
    Some(ui::nav_row(
        "update-available",
        "Update available",
        icon(&ui::icons::UPDATE, tokens::ICON_M).color(p.accent),
        None,
        ui::NavKind::Action(ui::press(|s: &mut app::State| s.update.reveal())),
        p,
    ))
}

pub fn dialog(s: &State, p: Palette, layers: &mut Vec<El>) {
    if !s.open {
        return;
    }
    let release = s.available.as_ref().filter(|_| s.load == Load::Available);
    let title = match (&s.load, release) {
        (Load::Available, Some(release)) => format!("Version {} is available", release.version),
        (Load::Installing, _) => match s.newer() {
            Some(version) => format!("Updating to version {version}…"),
            None => "Updating…".to_string(),
        },
        (Load::Failed(failure), _) => failure.title().to_string(),
        (Load::Current, _) => "You're up to date".to_string(),
        (Load::Idle | Load::Checking | Load::Available, _) => "Checking for updates…".to_string(),
    };
    let description = match s.load {
        Load::Failed(failure) => Some(failure.message().to_string()),
        Load::Current => Some(format!("You're running version {}.", crate::VERSION)),
        // why: Update does all of it, and the one thing the person sees is the app closing and opening, so the dialog says that first.
        Load::Available => release.map(|_| {
            format!(
                "{} installs it and opens again. It takes a few seconds.",
                crate::TITLE
            )
        }),
        Load::Installing => Some(format!("{} opens again when it's done.", crate::TITLE)),
        Load::Idle | Load::Checking => None,
    };
    let notes = release
        .filter(|release| !release.notes.is_empty())
        .map(|release| notes(&release.notes, p));
    ui::dialog(
        ui::Dialog {
            key: "update-dialog",
            title: &title,
            description: description.as_deref(),
            open: true,
        },
        notes,
        actions(s, p),
        |s: &mut app::State| s.update.close(),
        p,
        layers,
    );
}

// why: a release's notes are as long as its author made them, so they scroll inside a height the smallest window's dialog can hold.
fn notes(text: &str, p: Palette) -> El {
    col()
        .key("update-notes")
        .w_full()
        .max_h(super::metrics::NOTES_HEIGHT)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(
            ui::label(text, tokens::TEXT_M, tokens::WEIGHT_REGULAR, p.text)
                .w_full()
                .wrap_anywhere(),
        )
}

fn close() -> ui::Press {
    ui::press(|s: &mut app::State| s.update.close())
}

// why: a browser that didn't open is asked again with the address the app already has. Any other failure was the check's, so the check runs again.
fn retry(failure: Failure) -> ui::Press {
    if failure == Failure::Unopened {
        ui::press(|s: &mut app::State| s.update.download())
    } else {
        ui::press(|s: &mut app::State| s.update.check(true))
    }
}

fn actions(s: &State, p: Palette) -> Vec<El> {
    let dismiss = |name: &str| ui::secondary_button("update-later", name, close(), p);
    match s.load {
        Load::Available => vec![
            dismiss("Later"),
            ui::primary_button(
                "update-install",
                "Update",
                ui::press(app::install_update),
                p,
            ),
        ],
        Load::Failed(failure) => vec![
            dismiss("Close"),
            ui::primary_button("update-retry", "Try again", retry(failure), p),
        ],
        Load::Current => vec![ui::primary_button("update-later", "OK", close(), p)],
        Load::Idle | Load::Checking | Load::Installing => vec![dismiss("Close")],
    }
}
