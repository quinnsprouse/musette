use crate::{
    app::{self, Action, Preferences, Routed, Scene, Screen, Storage, ride},
    tokens::Palette,
};
use rune::{Cx, El, KeyEvent, Tx, Waker};

// why: this list is the only place a screen is registered, and its first line is Route::HOME.
macro_rules! screens {
    ($($route:ident => $module:ident),+ $(,)?) => {
        $(pub mod $module;)+

        spur_core::listed! {
            #[derive(Clone, Copy, Debug, PartialEq, Eq)]
            pub enum Route { $($route),+ }
        }

        pub struct Screens {
            $(pub $module: $module::State,)+
        }

        $(impl Routed for $module::State {
            const ROUTE: Route = Route::$route;
        })+

        impl Route {
            pub const HOME: Route = {
                let [home, ..] = Route::ALL;
                home
            };

            pub fn title(self) -> &'static str {
                match self {
                    $(Route::$route => <$module::State as Screen>::TITLE,)+
                }
            }

            pub fn view(self, s: &app::State, cx: &mut Cx<app::State>, p: Palette) -> El {
                match self {
                    $(Route::$route => <$module::State as Screen>::view(s, cx, p),)+
                }
            }

            pub fn key(self, s: &mut app::State, event: &KeyEvent, tx: &mut Tx) -> bool {
                match self {
                    $(Route::$route => <$module::State as Screen>::key(s, event, tx),)+
                }
            }

            pub fn scenes(self) -> &'static [Scene] {
                match self {
                    $(Route::$route => <$module::State as Screen>::SCENES,)+
                }
            }

            pub fn actions(self) -> &'static [Action] {
                match self {
                    $(Route::$route => <$module::State as Screen>::ACTIONS,)+
                }
            }
        }

        impl Screens {
            pub fn open(storage: &Storage, preferences: &Preferences, waker: &Waker) -> Screens {
                Screens {
                    $($module: Screen::open(storage, preferences, waker),)+
                }
            }

            pub fn scene(storage: &Storage, preferences: &Preferences, waker: &Waker) -> Screens {
                Screens {
                    $($module: Screen::scene(storage, preferences, waker),)+
                }
            }

            pub fn live(&mut self, storage: &Storage, overlay: &ride::Handle) {
                $(Screen::live(&mut self.$module, storage, overlay);)+
            }

            // why: every screen polls, so one screen's answer never hides another's.
            pub fn poll(&mut self, tx: &mut Tx) -> bool {
                [$(Screen::poll(&mut self.$module, tx)),+].contains(&true)
            }

            pub fn is_busy(&self) -> bool {
                [$(Screen::is_busy(&self.$module)),+].contains(&true)
            }

            pub fn is_modal(&self) -> bool {
                [$(Screen::is_modal(&self.$module)),+].contains(&true)
            }
        }
    };
}

screens! {
    Workouts => workouts,
    Settings => settings,
}
