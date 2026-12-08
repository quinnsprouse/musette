use crate::cases::{Tree, ids, member, screen, tooling};
use xtask::check_files;
use xtask::layout::APP;

fn store() -> String {
    screen("demo/store.rs")
}

fn view() -> String {
    screen("demo/view.rs")
}

fn tree() -> Tree {
    let tree = Tree::new();
    tree.write(&store(), "fn save() { std::fs::write(path, bytes); }\n")
        .write(&view(), "fn view() {}\n")
        .write(
            &member(APP, "build.rs"),
            "fn main() { println!(\"cargo:rerun-if-changed=x\"); }\n",
        )
        .write(&tooling("src/main.rs"), "fn main() {}\n")
        .write("README.md", "# Demo\n");
    tree
}

#[test]
fn named_files_say_which_were_checked_and_which_were_not_covered() {
    let tree = tree();
    let paths = [
        store(),
        format!("./{}", view()),
        member(APP, "build.rs"),
        tooling("src/main.rs"),
        "README.md".into(),
    ];
    let named = check_files(tree.root(), &paths);
    assert!(named.is_ok(), "{:?}", named.err());
    let Ok(named) = named else {
        return;
    };
    assert_eq!(ids(&named.rejections), ["atomic-writes"]);
    assert_eq!(named.checked, [store(), view()]);
    let not_covered: Vec<&str> = named
        .not_covered
        .iter()
        .map(|(path, _)| path.as_str())
        .collect();
    assert_eq!(
        not_covered,
        [
            member(APP, "build.rs"),
            tooling("src/main.rs"),
            "README.md".into()
        ]
    );
}

#[test]
fn an_absolute_path_inside_the_root_is_checked() {
    let tree = tree();
    let absolute = tree.root().join(store());
    let named = check_files(tree.root(), &[absolute.to_string_lossy().into_owned()]);
    assert!(named.is_ok_and(
        |named| ids(&named.rejections) == ["atomic-writes"] && named.checked == [store()]
    ));
}

#[test]
fn a_named_file_that_does_not_exist_fails() {
    let tree = tree();
    for missing in [screen("demo/stor.rs"), tooling("src/gone.rs")] {
        assert!(
            check_files(tree.root(), std::slice::from_ref(&missing)).is_err(),
            "{missing}"
        );
    }
}
