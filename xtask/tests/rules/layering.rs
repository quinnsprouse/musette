use crate::cases::{
    app, assert_accepts, assert_allows, assert_rejects, core, frame, recipe, screen, ui,
};

#[test]
fn screens_do_not_import_each_other() {
    let view = screen("settings/view.rs");
    assert_rejects(
        &view,
        "screen-imports",
        &[
            "use crate::screens::workouts::State;",
            "use crate::screens::{workouts, settings};",
            "use super::super::workouts::Store;",
            "fn bad() { crate::screens::workouts::view(); }",
        ],
    );
    assert_rejects(
        &screen("settings/mod.rs"),
        "screen-imports",
        &["use super::workouts;", "use super::workouts::State;"],
    );
    assert_accepts(
        &view,
        &[
            "use super::{Section, State};",
            "use crate::app::{self, Route};",
            "use crate::screens::settings::State;",
            "use crate::{tokens::{self, Palette}, ui};",
            "use spur_core::zone::Ftp;",
        ],
    );
    assert_accepts(
        &frame("scenes.rs"),
        &["use crate::screens::{workouts, settings};"],
    );
}

#[test]
fn screens_do_not_reach_into_each_others_state() {
    let view = screen("settings/view.rs");
    assert_rejects(
        &view,
        "screen-imports",
        &[
            "fn bad(s: &mut app::State) { s.screens.workouts.toggle_sidebar(); }",
            "fn bad(s: &app::State) -> usize { s.screens.workouts.pins().len() }",
            "fn bad(app: &mut app::State) { keys(&mut app.screens.workouts); }",
        ],
    );
    assert_accepts(
        &view,
        &[
            "fn fine(s: &mut app::State) { s.screens.settings.section = Section::General; }",
            "fn fine(s: &app::State) -> bool { s.screens.settings.is_busy() }",
            "fn fine(s: &app::State) -> bool { s.workouts.is_busy() }",
        ],
    );
    for path in [frame("mod.rs"), screen("mod.rs"), app("lib.rs")] {
        assert_allows(
            &path,
            "screen-imports",
            &[
                "fn every(s: &mut app::State, tx: &mut Tx) { s.screens.workouts.poll(tx); s.screens.settings.poll(tx); }",
            ],
        );
    }
}

#[test]
fn reusable_ui_and_recipes_import_neither_screens_the_frame_nor_the_domain() {
    for path in [ui("table.rs"), recipe("list.rs")] {
        assert_rejects(
            &path,
            "shared-imports",
            &[
                "use crate::screens::workouts::State;",
                "use crate::app::{self, State};",
                "use super::super::app::Storage;",
                "use super::super::screens::workouts;",
                "use spur_core::zone::Ftp;",
                "fn bad(ftp: spur_core::zone::Ftp) {}",
            ],
        );
        assert_accepts(
            &path,
            &[
                "use crate::tokens::Palette;",
                "use super::controls::label;",
                "use spur_core_widgets::Chip;",
                "spur_core::listed! { enum Plan { Starter, Team } }",
            ],
        );
    }
    assert_accepts(
        &screen("clients/view.rs"),
        &["use crate::app::State;", "use spur_core::zone::Ftp;"],
    );
}

#[test]
fn std_names_are_imported_one_by_one() {
    for path in [app("lib.rs"), core("query.rs")] {
        assert_rejects(
            &path,
            "std-glob",
            &["use std::*;", "use std::collections::*;"],
        );
        assert_accepts(
            &path,
            &[
                "use super::*;",
                "use std::collections::{BTreeMap, BTreeSet};",
            ],
        );
    }
}
