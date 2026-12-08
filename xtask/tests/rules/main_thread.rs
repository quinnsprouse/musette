use crate::cases::{
    app, assert_accepts, assert_allows, assert_rejects, core, frame, platform, screen, ui,
};

#[test]
fn blocking_calls_stay_out_of_views_and_the_frame() {
    for path in [
        ui("workspace.rs"),
        screen("workouts/view.rs"),
        screen("workouts/mod.rs"),
        screen("workouts/scenes.rs"),
        screen("workouts/services.rs"),
        frame("storage.rs"),
        app("jobs.rs"),
        app("lib.rs"),
    ] {
        assert_rejects(
            &path,
            "blocking-io",
            &[
                "use std::fs;",
                "use std::fs as files;",
                "use std::{sync::Mutex, ops::Range};",
                "fn bad() { std::thread::sleep(duration); }",
                "fn bad() { std::fs::read(path); }",
                "use std::fs::*;",
                "fn bad() { tokio::spawn(work); }",
            ],
        );
        assert_accepts(
            &path,
            &[
                "use std::{sync::Arc, ops::Range};",
                "use std::thread_local;",
                "use std::fs_extra::Copy;",
            ],
        );
    }
}

#[test]
fn a_screens_service_and_store_trees_may_block() {
    for path in [
        screen("workouts/service.rs"),
        screen("workouts/service/changes.rs"),
        screen("workouts/store.rs"),
        screen("inbox/store/records.rs"),
    ] {
        assert_accepts(
            &path,
            &[
                "use std::fs;",
                "fn load() { std::fs::read(path); }",
                "fn run() { std::thread::scope(|s| work(s)); }",
            ],
        );
    }
    assert_allows(&core("query.rs"), "blocking-io", &["use std::sync::Mutex;"]);
}

#[test]
fn nothing_spawns_unbounded_work() {
    for path in [
        screen("workouts/service.rs"),
        core("query.rs"),
        platform("lib.rs"),
    ] {
        assert_rejects(
            &path,
            "unbounded-work",
            &[
                "use async_channel::unbounded as queue;",
                "fn bad() { std::thread::spawn(work); }",
                "fn bad() { let (tx, rx) = std::sync::mpsc::channel(); }",
            ],
        );
        assert_allows(
            &path,
            "unbounded-work",
            &["fn fine() { async_channel::bounded(4); }"],
        );
    }
}

#[test]
fn preferences_stay_in_the_app_frame() {
    for path in [
        screen("workouts/mod.rs"),
        screen("workouts/store.rs"),
        ui("form.rs"),
    ] {
        assert_rejects(
            &path,
            "prefs-in-frame",
            &[
                "use rune::prefs::Prefs;",
                "use rune::{Latest, prefs::Prefs as Saved};",
                "fn open() { rune::prefs::Prefs::memory(); }",
            ],
        );
    }
    for path in [frame("preferences.rs"), frame("storage.rs")] {
        assert_accepts(&path, &["use rune::prefs::Prefs;"]);
    }
}

#[test]
fn building_a_view_starts_no_work() {
    let path = screen("clients/view.rs");
    for operation in [
        "request",
        "request_opt",
        "request_if_changed",
        "spawn",
        "lock",
        "wait",
    ] {
        assert_rejects(
            &path,
            "render-work",
            &[
                &format!("impl View {{ fn view(&mut self) {{ s.results.{operation}(); }} }}"),
                &format!("fn view() {{ s.results.{operation}(); }}"),
                &format!("fn view() {{ items.map(|item| s.results.{operation}()); }}"),
                &format!("fn view() {{ col().children(vec![s.results.{operation}()]); }}"),
            ],
        );
        assert_allows(
            &path,
            "render-work",
            &[&format!(
                "fn update() {{ s.results.{operation}(1, work); }}"
            )],
        );
    }
}

#[test]
fn view_code_is_what_view_reaches_in_its_file() {
    let path = screen("clients/view.rs");
    assert_rejects(
        &path,
        "render-work",
        &[
            "fn view(s: &State) -> El { header(s) }\nfn header(s: &State) -> El { s.results.request(1, work); el() }",
            "fn view(s: &State) -> El { col().child(header(s)) }\nfn header(s: &State) -> El { title(s) }\nfn title(s: &State) -> El { s.lock(); el() }",
            "fn view(s: &State) -> El { s.header() }\nimpl State { fn header(&self) -> El { self.done.wait(); el() } }",
        ],
    );
    assert_accepts(
        &path,
        &[
            "impl View { fn view(&mut self) { el().child(label); } }",
            "fn view() { el().on_press(|s: &mut State| s.results.request(1, work)); }",
            "fn view() { ui::secondary_button(KEY, NAME, ui::press(|s: &mut State| s.results.request(1, work)), p); }",
            "fn view() -> El { el().on_press(|s: &mut State| refresh(s)) }\nfn refresh(s: &mut State) { s.results.request(1, work); }",
            "fn view() -> El { el() }\nfn refresh(s: &mut State) { s.results.request(1, work); }",
        ],
    );
}

#[test]
fn a_function_that_builds_an_element_is_view_code_without_a_view() {
    let path = screen("clients/chart.rs");
    assert_rejects(
        &path,
        "render-work",
        &[
            "pub fn chart(s: &State) -> El { s.results.request(1, work); el() }",
            "pub fn bars(s: &State) -> Vec<El> { s.results.lock(); Vec::new() }",
            "pub fn sidebar(s: &State) -> Sidebar { s.results.wait(); Sidebar::Shown(el()) }",
            "pub fn chart(s: &State) -> El { axis(s) }\nfn axis(s: &State) -> u32 { s.results.spawn(); 0 }",
        ],
    );
    assert_accepts(
        &path,
        &[
            "pub fn refresh(s: &mut State) -> bool { s.results.request(1, work); true }",
            "pub fn chart(s: &State) -> El { el().on_press(|s: &mut State| s.results.request(1, work)) }",
        ],
    );
}

#[test]
fn a_trait_default_body_is_walked_like_any_function() {
    let path = screen("clients/view.rs");
    assert_rejects(
        &path,
        "render-work",
        &[
            "trait Page { fn view(&self) -> El { self.results.request(1, work); el() } }",
            "trait Page { fn view(&self) -> u8 { header(self) } }\nfn header(page: &impl Page) -> u8 { page.results.lock(); 0 }",
        ],
    );
}

#[test]
fn code_inside_a_macro_transcriber_is_checked() {
    let path = screen("mod.rs");
    assert_rejects(
        &path,
        "render-work",
        &[
            "macro_rules! screens { ($($route:ident => $module:ident),+ $(,)?) => { impl Route { pub fn view(self, s: &State) -> El { match self { $(Route::$route => $module::State::view(s.results.request(1, work)),)+ } } } }; }",
        ],
    );
    assert_rejects(
        &path,
        "blocking-io",
        &[
            "macro_rules! screens { ($($module:ident),+) => { $(pub mod $module;)+ fn read() { std::fs::read(PATH); } }; }",
        ],
    );
    assert_accepts(
        &path,
        &[
            "macro_rules! screens { ($($module:ident),+) => { $(pub mod $module;)+ pub struct Screens { $(pub $module: $module::State,)+ } }; }\nscreens! { workouts, settings }",
        ],
    );
}
