use crate::support::{State, act, press, rect, runtime, settle};
use rune::{Key, Runtime};
use spur::app::Route;
use spur::tokens::WINDOW;

fn open() -> Runtime<State> {
    let mut rt = runtime("scaffold_screen/empty", false, WINDOW);
    settle(&mut rt);
    rt
}

#[test]
fn it_opens_on_its_route() {
    let rt = open();
    assert_eq!(rt.state.route, Route::ScaffoldScreen);
    for key in ["scaffold-screen", "scaffold-screen-back"] {
        assert!(rect(&rt, key).is_some(), "scaffold_screen has no {key}");
    }
}

#[test]
fn escape_and_the_back_button_return_home() {
    let mut rt = open();
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.route, Route::HOME);
    let mut rt = open();
    act(&mut rt, "scaffold-screen-back");
    assert_eq!(rt.state.route, Route::HOME);
}
