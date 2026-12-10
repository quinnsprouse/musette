mod detail;
mod keys;
mod list;
mod metrics;
mod sample;
mod scenes;
mod service;
mod source;
mod view;
mod words;

pub use detail::BLOCKS;
pub use list::TABLE;
pub use service::{
    DOWNLOADED, EXTENSION, FOLDER, MAX_ARCHIVE_BYTES, MAX_FILE_BYTES, MAX_FILES, MAX_FOLDERS,
    MAX_PATCHED_BYTES, MAX_PATCHED_FILES, choose, clear, load_shipped, reload,
};
pub use source::{Entry, FolderError, Kind, Place, Source, names};

use crate::{
    app::{
        self, Action, Menu, Pref, Preferences, Route, Scene, Scope, Screen, Storage,
        ride::{
            self,
            builtin::{Builtin, Places},
        },
    },
    jobs::Jobs,
    tokens::Palette,
};
use rune::{Cx, El, KeyEvent, Tx, Waker};
use spur_core::workout::Plan;
use std::{path::PathBuf, sync::Arc};

// why: the chosen workout's place and file name, so the choice outlives a relaunch.
pub const CHOSEN: Pref<Option<String>> = Pref::new("workout");
pub const ROW_PREFIX: &str = "workout-";

pub fn row_key(index: usize) -> String {
    format!("{ROW_PREFIX}{index}")
}

// why: what one read brings back: the rider's folder, and the workouts Zwift ships.
type Loaded = (Result<Vec<Entry>, FolderError>, Builtin);

// why: `source` changes only in service::publish. `chosen` is the remembered choice, which may name a file the folder no longer holds; `sent` is the last chosen plan the overlay was given, so a reload that finds the same file sends nothing.
pub struct State {
    source: Source,
    chosen: Option<Arc<str>>,
    collapsed: bool,
    folder: Option<PathBuf>,
    own_places: Option<Places>,
    own: Arc<Builtin>,
    overlay: Option<ride::Handle>,
    sent: Plan,
    loads: Jobs<Loaded>,
}

impl State {
    fn new(storage: &Storage, chosen: Option<String>, waker: &Waker) -> State {
        State {
            source: Source::Loading,
            chosen: chosen.map(Arc::from),
            collapsed: false,
            folder: storage.workouts().map(PathBuf::from),
            own_places: storage.builtin().cloned(),
            own: Arc::default(),
            overlay: None,
            sent: Plan::None,
            loads: Jobs::new(waker.clone()),
        }
    }

    pub fn source(&self) -> &Source {
        &self.source
    }

    // why: the workouts Zwift ships, as the last read found them; none until a live launch has read them.
    pub fn own(&self) -> &Builtin {
        &self.own
    }

    pub fn entries(&self) -> &[Entry] {
        match &self.source {
            Source::Ready(entries) => entries,
            Source::Loading | Source::Failed(_) => &[],
        }
    }

    pub fn entry(&self, index: usize) -> Option<&Entry> {
        self.entries().get(index)
    }

    pub fn chosen(&self) -> Option<&str> {
        self.chosen.as_deref()
    }

    pub fn chosen_index(&self) -> Option<usize> {
        let chosen = self.chosen.as_deref()?;
        self.entries().iter().position(|entry| &*entry.id == chosen)
    }

    pub fn chosen_entry(&self) -> Option<&Entry> {
        self.entry(self.chosen_index()?)
    }

    pub fn is_collapsed(&self) -> bool {
        self.collapsed
    }

    pub fn toggle_sidebar(&mut self) {
        self.collapsed = !self.collapsed;
    }
}

fn open_workouts(s: &mut app::State, tx: &mut Tx) {
    app::show(s, Route::Workouts, tx);
}

fn reload_workouts(s: &mut app::State, _: &mut Tx) {
    reload(&mut s.screens.workouts);
}

impl Screen for State {
    const TITLE: &'static str = "Workouts";
    const SCENES: &'static [Scene] = scenes::SCENES;
    const ACTIONS: &'static [Action] = app::gated![
        State,
        Action {
            id: "workouts",
            title: "Workouts",
            menu: Menu::View,
            shortcut: Some("cmd+1"),
            scope: Scope::Anywhere,
            run: open_workouts,
        },
        Action {
            id: "reload-workouts",
            title: "Reload Workouts",
            menu: Menu::View,
            shortcut: Some("cmd+r"),
            scope: Scope::Showing,
            run: reload_workouts,
        },
    ];

    fn open(storage: &Storage, preferences: &Preferences, waker: &Waker) -> State {
        let mut state = State::new(storage, preferences.get(CHOSEN), waker);
        reload(&mut state);
        state
    }

    fn scene(storage: &Storage, preferences: &Preferences, waker: &Waker) -> State {
        let mut state = State::new(storage, preferences.get(CHOSEN), waker);
        service::publish(&mut state, Source::Ready(sample::entries()));
        state
    }

    fn live(&mut self, storage: &Storage, overlay: &ride::Handle) {
        self.folder = storage.workouts().map(PathBuf::from);
        self.own_places = storage.builtin().cloned();
        self.overlay = Some(overlay.clone());
        reload(self);
    }

    fn view(app: &app::State, _: &mut Cx<app::State>, p: Palette) -> El {
        view::view(app, p)
    }

    fn key(app: &mut app::State, event: &KeyEvent, tx: &mut Tx) -> bool {
        keys::key(app, event, tx)
    }

    fn poll(&mut self, tx: &mut Tx) -> bool {
        service::poll(self, tx)
    }

    fn is_busy(&self) -> bool {
        self.loads.is_busy()
    }
}
