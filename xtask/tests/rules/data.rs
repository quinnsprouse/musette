use crate::cases::{assert_accepts, assert_allows, assert_rejects, core, recipe, screen, ui};

#[test]
fn files_are_written_atomically() {
    for path in [screen("clients/store.rs"), screen("workouts/store.rs")] {
        assert_rejects(
            &path,
            "atomic-writes",
            &[
                "fn save(path: &Path, bytes: &[u8]) -> io::Result<()> { std::fs::write(path, bytes) }",
                "use std::fs;\nfn save(path: &Path, bytes: &[u8]) -> io::Result<()> { fs::write(path, bytes) }",
                "use std::fs::write;",
                "use std::fs::{self, write as put};",
            ],
        );
        assert_accepts(
            &path,
            &[
                "use std::fs;\nfn save(path: &Path) -> io::Result<()> { fs::rename(path, path) }",
                "fn save(file: &mut File, bytes: &[u8]) -> io::Result<()> { file.write_all(bytes) }",
                "use cache::myfs::write;",
            ],
        );
    }
}

#[test]
fn the_core_touches_no_files_network_clock_or_environment() {
    let path = core("date.rs");
    assert_rejects(
        &path,
        "core-io",
        &[
            "use std::env;",
            "fn now() { std::time::Instant::now(); }",
            "use std::{fs, net::TcpStream};",
            "fn run() { std::process::Command::new(x); }",
        ],
    );
    assert_accepts(&path, &["use std::{cmp::Ordering, fmt};"]);
    assert_allows(&screen("clients/service.rs"), "core-io", &["use std::env;"]);
}

#[test]
fn the_core_keeps_a_stable_order() {
    let path = core("query.rs");
    assert_rejects(
        &path,
        "core-order",
        &[
            "use std::collections::HashMap;",
            "use std::collections::{HashSet as Seen, BTreeMap};",
            "fn seen() -> std::collections::HashSet<u32> { Default::default() }",
            "fn seen(map: &collections::HashMap<u32, u32>) {}",
            "use std::collections::hash_map::Entry;",
        ],
    );
    assert_accepts(
        &path,
        &[
            "use std::collections::{BTreeMap, BTreeSet};",
            "fn ids(mut v: Vec<u32>) { v.sort(); }",
        ],
    );
    assert_accepts(
        &screen("clients/mod.rs"),
        &["use std::collections::HashMap;"],
    );
}

#[test]
fn data_rows_are_built_inside_virtual_rows() {
    for path in [screen("clients/view.rs"), recipe("list.rs")] {
        assert_rejects(
            &path,
            "virtual-rows",
            &[
                "fn view(s: &State) -> El { col().children(s.rows.iter().map(|r| ui::table_row(&TRACKS, cells(r), p))) }",
                "fn view() -> El { col().children([table_row(&TRACKS, [a], p)]) }",
                "fn row(i: usize) -> El { ui::table_row(&TRACKS, [a], p) }\nfn view() -> El { col().children([row(0)]) }",
                "fn view() -> El { col().children(vec![ui::table_row(&TRACKS, [a], p)]) }",
                "fn view() -> El { ui::table_rows(TABLE, n, key, |s: &State, i| row()).child(ui::table_row(name, &TRACKS, [a], p)) }",
                "fn view() -> El { ui::data_table(TABLE, name, None, None, col().children([ui::table_row(name, &TRACKS, [a], p)]), p) }",
                "fn view(s: &State) -> El { row().children(s.items.iter().map(|item| ui::card(key, name, false, top, body, p))) }",
            ],
        );
        assert_accepts(
            &path,
            &[
                "fn view() -> El { col().virtual_rows(n, tokens::ROW, key, move |s: &State, i| ui::table_row(&TRACKS, cells(s, i), p)) }",
                "fn item(s: &State, i: usize) -> El { ui::table_row(&TRACKS, [a], p) }\nfn view() -> El { col().virtual_rows(n, tokens::ROW, key, move |s: &State, i| item(s, i)) }",
                "fn line(i: usize) -> El { ui::table_row(&TRACKS, [a], p) }\nfn item(s: &State, i: usize) -> El { line(i) }\nfn view() -> El { col().virtual_rows(n, tokens::ROW, key, move |s: &State, i| item(s, i)) }",
                "fn header() -> El { ui::header_row(&TRACKS, [a], p) }",
                "fn view() -> El { ui::table_rows(TABLE, n, key, move |s: &State, i| ui::table_row(name, &TRACKS, cells(s, i), p)) }",
                "fn item(s: &State, i: usize) -> El { ui::table_row(name, &TRACKS, [a], p) }\nfn view() -> El { ui::table_rows(TABLE, n, key, move |s: &State, i| item(s, i)) }",
            ],
        );
    }
    assert_accepts(
        &ui("gallery/tables.rs"),
        &["fn table() -> El { col().children([table_row(&TRACKS, [a], p)]) }"],
    );
}

#[test]
fn a_row_builder_is_row_code_only_when_every_caller_is() {
    let path = screen("clients/cards.rs");
    assert_rejects(
        &path,
        "virtual-rows",
        &[
            "fn item(s: &State, i: usize) -> El { ui::table_row(name, &TRACKS, [a], p) }\nfn view() -> El { ui::table_rows(TABLE, n, key, move |s: &State, i| item(s, i)).child(item(s, 0)) }",
            "fn item(s: &State, i: usize) -> El { ui::table_row(name, &TRACKS, [a], p) }\nfn first(s: &State) -> El { item(s, 0) }\nfn view() -> El { ui::table_rows(TABLE, n, key, move |s: &State, i| item(s, i)).child(first(s)) }",
            "pub fn card(s: &State) -> El { ui::card(key, name, false, top, body, p) }",
        ],
    );
    assert_accepts(
        &path,
        &[
            "fn card(s: &State, i: usize) -> El { ui::card(key, name, false, top, body, p) }\nfn line(s: &State, i: usize) -> El { row().children([card(s, i)]) }\nfn view() -> El { col().virtual_rows(n, LINE, key, move |s: &State, i| line(s, i)) }",
        ],
    );
}
