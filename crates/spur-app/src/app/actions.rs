use super::{Routed, State};
use crate::{log, screens::Route};
use rune::{Key, KeyEvent, MenuItem, Shortcut, Tx};
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Menu {
    App,
    File,
    Edit,
    View,
}

impl Menu {
    pub fn title(self) -> Option<&'static str> {
        match self {
            Menu::App => None,
            Menu::File => Some("File"),
            Menu::Edit => Some("Edit"),
            Menu::View => Some("View"),
        }
    }
}

pub struct Action {
    pub id: &'static str,
    pub title: &'static str,
    pub menu: Menu,
    pub shortcut: Option<&'static str>,
    pub scope: Scope,
    pub run: fn(&mut State, &mut Tx),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Showing,
    Anywhere,
}

impl State {
    pub fn allows<T: Routed>(&self, scope: Scope) -> bool {
        (scope == Scope::Anywhere || self.route == T::ROUTE) && !self.is_modal()
    }
}

// why: Rune's MenuItem takes a plain fn, so the frame can't wrap an action when it runs. This writes each row's `run` behind `allows` for the scope that row declares, so an action can't act where its row says it doesn't. Rows keep the field order of `Action`. Settings, the only screen, lists no action, so the macro is exported for the screen that does, as `app::gated!`.
#[macro_export]
macro_rules! gated {
    ($screen:ty, $(Action {
        id: $id:expr,
        title: $title:expr,
        menu: $menu:expr,
        shortcut: $shortcut:expr,
        scope: $scope:expr,
        run: $run:ident $(,)?
    }),+ $(,)?) => {
        &[$($crate::app::Action {
            id: $id,
            title: $title,
            menu: $menu,
            shortcut: $shortcut,
            scope: $scope,
            run: {
                fn gated(s: &mut $crate::app::State, tx: &mut rune::Tx) {
                    if s.allows::<$screen>($scope) {
                        $run(s, tx);
                    }
                }
                gated
            },
        }),+]
    };
}

struct Bound {
    action: &'static Action,
    chord: Option<Shortcut>,
}

impl Bound {
    fn new(action: &'static Action) -> Bound {
        let chord = action
            .shortcut
            .and_then(|text| match text.parse::<Shortcut>() {
                Ok(chord) => Some(chord),
                Err(error) => {
                    log::event("actions", format_args!("{}: {error}", action.id));
                    None
                }
            });
        Bound { action, chord }
    }

    fn menu_item(&self) -> MenuItem<State> {
        let action = self.action;
        let item = MenuItem::new(action.title, action.run)
            .id(action.id)
            .keys_first();
        let item = match action.menu.title() {
            Some(menu) => item.menu(menu),
            None => item,
        };
        match &self.chord {
            Some(chord) => item.key_equivalent(chord.clone()),
            None => item,
        }
    }

    fn is_pressed(&self, event: &KeyEvent) -> bool {
        let (Some(chord), Key::Command(typed)) = (&self.chord, &event.key) else {
            return false;
        };
        let (want, held) = (chord.modifiers(), event.mods);
        // why: AppKit matches a menu's key equivalent by the character typed, which is the last of menu_keycaps.
        let named = chord
            .menu_keycaps()
            .pop()
            .unwrap_or_default()
            .to_lowercase();
        (want.cmd, want.ctrl, want.alt, want.shift) == (held.cmd, held.ctrl, held.alt, held.shift)
            && named == typed.to_lowercase().to_string()
    }
}

pub fn actions() -> impl Iterator<Item = &'static Action> {
    const UPDATE: Action = Action {
        id: "check-updates",
        title: "Check for Updates…",
        menu: Menu::App,
        shortcut: None,
        scope: Scope::Anywhere,
        run: super::update::requested,
    };
    Route::ALL
        .into_iter()
        .flat_map(Route::actions)
        .chain(crate::UPDATE_FEED.map(|_| &UPDATE))
}

fn bound() -> &'static [Bound] {
    // why: each chord is parsed once, so one that doesn't parse is logged once, not on every key.
    static BOUND: LazyLock<Vec<Bound>> = LazyLock::new(|| actions().map(Bound::new).collect());
    &BOUND
}

pub fn menu_items() -> impl Iterator<Item = MenuItem<State>> {
    bound().iter().map(Bound::menu_item)
}

pub fn key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    let Some(bound) = bound().iter().find(|bound| bound.is_pressed(event)) else {
        return false;
    };
    (bound.action.run)(s, tx);
    true
}
