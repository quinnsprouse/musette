use crate::cases::{assert_accepts, assert_rejects, core, found, screen};
use xtask::MAX_HANDLER_STATEMENTS;

#[test]
fn handlers_name_what_happens_and_the_work_lives_elsewhere() {
    let path = screen("clients/view.rs");
    assert_rejects(
        &path,
        "handler-size",
        &[
            "fn view() -> El { el().on_press(|s: &mut app::State| { s.a = 1; s.b = 2; service::refresh(&mut s.clients); }) }",
            "fn view() -> El { el().on_key(|s: &mut State, e: &KeyEvent, tx: &mut Tx| { let a = 1; let b = 2; tx.blur(); true }) }",
            "fn view() -> El { ui::secondary_button(KEY, NAME, ui::press(|s: &mut app::State| { s.a = 1; s.b = 2; service::refresh(&mut s.clients); }), p) }",
            "fn view() -> El { ui::icon_button(KEY, NAME, &icons::BACK, ui::press_tx(|s: &mut app::State, tx| { s.a = 1; s.b = 2; app::show(s, Route::HOME, tx); }), p) }",
        ],
    );
    assert_accepts(
        &path,
        &[
            "fn view() -> El { el().on_press(|s: &mut app::State| service::refresh(&mut s.clients)) }",
            "fn view() -> El { el().on_press(|s: &mut app::State| { s.clients.sort = key; service::refresh(&mut s.clients); }) }",
            "fn view() -> El { el().on_press(load) }",
            "fn view() -> El { ui::secondary_button(KEY, NAME, ui::press(|s: &mut app::State| service::refresh(&mut s.clients)).when(ready), p) }",
            "fn view() -> El { el().on_press_tx(move |s: &mut app::State, tx| { let place = s.place(); service::navigate(s, place, tx); }) }",
            "fn view() -> El { el().child(col().map(|s| { let a = 1; let b = 2; let c = 3; a })) }",
        ],
    );
    assert_accepts(
        &core("query.rs"),
        &["fn f() { x.on_press(|s| { a(); b(); c(); }); }"],
    );
}

#[test]
fn every_ui_control_that_takes_a_handler_is_checked() {
    let path = screen("clients/view.rs");
    assert_rejects(
        &path,
        "handler-size",
        &[
            "fn view(s: &State) -> El { ui::text_field(KEY, &s.name, NAME, ui::edit(|s: &mut app::State| { s.a = 1; s.b = 2; &mut s.name }), p) }",
            "fn view(s: &State) -> El { ui::picker(KEY, NAME, OPTIONS, s.plan, |s: &mut app::State, plan| { s.a = plan; s.b = 2; s.c = 3; }, p) }",
            "fn view(s: &State, layers: &mut Vec<El>) { ui::dialog(head, [], [], |s: &mut app::State| { s.a = 1; s.b = 2; s.c = 3; }, p, layers) }",
            "fn view(s: &State) -> El { picker(KEY, NAME, OPTIONS, s.plan, |s: &mut app::State, plan| { s.a = plan; s.b = 2; s.c = 3; }, p) }",
        ],
    );
    assert_accepts(
        &path,
        &[
            "fn view(s: &State) -> El { ui::text_field(KEY, &s.name, NAME, ui::edit(|s: &mut app::State| &mut s.name), p) }",
            "fn view(s: &State) -> El { ui::picker(KEY, NAME, ui::Options { all: &Plan::ALL, title: Plan::title }, s.plan, |s: &mut app::State, plan| s.plan = plan, p) }",
        ],
    );
}

#[test]
fn only_the_closures_a_handler_call_takes_run_on_an_event() {
    let path = screen("clients/view.rs");
    assert_rejects(
        &path,
        "render-work",
        &[
            "fn view(s: &State) -> El { ui::picker(KEY, s.results.request(1, work), OPTIONS, s.plan, |s: &mut app::State, plan| s.plan = plan, p) }",
        ],
    );
    assert_accepts(
        &path,
        &[
            "fn view(s: &State) -> El { ui::picker(KEY, NAME, OPTIONS, s.plan, |s: &mut app::State, plan| s.results.request(plan, work), p) }",
        ],
    );
}

#[test]
fn the_limit_is_the_constant_the_rule_states() {
    let path = screen("clients/view.rs");
    let handler = |statements: usize| {
        let body = "s.a = 1; ".repeat(statements);
        format!("fn view() -> El {{ el().on_press(|s: &mut State| {{ {body} }}) }}")
    };
    assert!(found(&path, &handler(MAX_HANDLER_STATEMENTS)).is_empty());
    let over = found(&path, &handler(MAX_HANDLER_STATEMENTS.saturating_add(1)));
    assert!(
        over.iter()
            .any(|rejection| rejection.rule.id == "handler-size"),
        "{over:?}"
    );
}
