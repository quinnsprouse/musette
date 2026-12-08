use crate::support::{State, runtime, settle};
use rune::Runtime;
use spur::app::Route;
use spur::tokens::WINDOW;

// why: the generic tests walk what the app declares (every action, scene and control) and take what only a screen's own tests know from that screen's entry, so replacing a screen means replacing its entry. A screen without actions, a modal or quiet controls needs none.
pub struct Rows {
    pub route: Route,
    // why: gives an action something to do, from the screen's first scene; an action that can act there needs nothing.
    pub arrange: fn(&str, &mut Runtime<State>),
    // why: opens one of the screen's modals; every action, whichever screen it belongs to, must then do nothing.
    pub modal: Option<fn(&mut Runtime<State>)>,
    // why: what of the screen's state an action can change; the actions tests compare it, with the route, before and after.
    pub snapshot: fn(&State) -> String,
    // why: (scene, key) for a control whose effect doesn't show in the tree, because what it asks for already holds or the effect leaves the app.
    pub quiet: &'static [(&'static str, &'static str)],
}

pub const SCREENS: &[Rows] = &[crate::workouts::ROWS, crate::settings::ROWS];

pub fn first_scene(route: Route) -> &'static str {
    let scene = route.scenes().first().map(|(name, _)| *name);
    assert!(scene.is_some(), "{route:?} lists no scene");
    scene.unwrap_or_default()
}

pub fn start(route: Route) -> Runtime<State> {
    let mut rt = runtime(first_scene(route), false, WINDOW);
    settle(&mut rt);
    rt
}
