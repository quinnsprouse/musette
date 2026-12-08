use proc_macro2::{TokenStream, TokenTree};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};
use xtask::layout::{
    self, CORE, CRATES, FRAME_MODULE, PLATFORM, RECIPES_MODULE, SRC, TESTS, TOKENS_MODULE, TOOLING,
    UI_MODULE,
};
use xtask::{Rejection, check_file};

pub fn app(path: &str) -> String {
    format!("{}/{path}", layout::in_app(&[]))
}

pub fn screen(path: &str) -> String {
    format!("{}/{path}", layout::screens())
}

pub fn ui(path: &str) -> String {
    format!("{}/{path}", layout::in_app(&[UI_MODULE]))
}

pub fn recipe(path: &str) -> String {
    format!("{}/{path}", layout::in_app(&[RECIPES_MODULE]))
}

pub fn tokens(path: &str) -> String {
    format!("{}/{path}", layout::in_app(&[TOKENS_MODULE]))
}

pub fn frame(path: &str) -> String {
    format!("{}/{path}", layout::in_app(&[FRAME_MODULE]))
}

pub fn app_test(path: &str) -> String {
    format!("{}/{path}", layout::app_tests())
}

pub fn member(name: &str, path: &str) -> String {
    format!("{CRATES}/{name}/{path}")
}

pub fn core(path: &str) -> String {
    member(CORE, &format!("{SRC}/{path}"))
}

pub fn core_test(path: &str) -> String {
    member(CORE, &format!("{TESTS}/{path}"))
}

pub fn platform(path: &str) -> String {
    member(PLATFORM, &format!("{SRC}/{path}"))
}

pub fn tooling(path: &str) -> String {
    format!("{TOOLING}/{path}")
}

pub fn found(path: &str, source: &str) -> Vec<Rejection> {
    let result = check_file(path, source);
    assert!(result.is_ok(), "invalid fixture {source}: {result:?}");
    result.unwrap_or_default()
}

pub fn ids(found: &[Rejection]) -> Vec<&'static str> {
    found.iter().map(|rejection| rejection.rule.id).collect()
}

pub fn assert_rejects(path: &str, rule: &str, sources: &[&str]) {
    for source in sources {
        let found = ids(&found(path, source));
        assert!(
            found.contains(&rule),
            "{path} did not reject {source} for {rule}: {found:?}"
        );
    }
}

pub fn assert_allows(path: &str, rule: &str, sources: &[&str]) {
    for source in sources {
        let found = ids(&found(path, source));
        assert!(
            !found.contains(&rule),
            "{path} rejected {source} for {rule}"
        );
    }
}

pub fn assert_accepts(path: &str, sources: &[&str]) {
    for source in sources {
        let found = ids(&found(path, source));
        assert!(found.is_empty(), "{path} rejected {source}: {found:?}");
    }
}

pub fn repository() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap_or(Path::new(env!("CARGO_MANIFEST_DIR")))
}

pub fn read(relative: &str) -> String {
    let source = fs::read_to_string(repository().join(relative));
    assert!(source.is_ok(), "{relative} can be read: {source:?}");
    source.unwrap_or_default()
}

fn literals(tokens: TokenStream, found: &mut Vec<String>) {
    for tree in tokens {
        match tree {
            TokenTree::Literal(literal) => {
                found.extend(
                    syn::parse_str::<syn::LitStr>(&literal.to_string()).map(|text| text.value()),
                );
            }
            TokenTree::Group(group) => literals(group.stream(), found),
            TokenTree::Ident(_) | TokenTree::Punct(_) => {}
        }
    }
}

pub fn strings(relative: &str) -> Vec<String> {
    let tokens = read(relative).parse::<TokenStream>();
    assert!(tokens.is_ok(), "{relative} lexes: {tokens:?}");
    let mut found = Vec::new();
    literals(tokens.unwrap_or_default(), &mut found);
    assert!(!found.is_empty(), "{relative} names nothing");
    found
}

pub fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

// why: a name is found as a whole word: an end that is a word character must not touch another, so `table_row` is not found in `table_rows`.
pub fn has_word(text: &str, name: &str) -> bool {
    let starts_word = name.starts_with(is_word_char);
    let ends_word = name.ends_with(is_word_char);
    text.match_indices(name).any(|(at, _)| {
        let before = text.get(..at).and_then(|head| head.chars().next_back());
        let after = text
            .get(at.saturating_add(name.len())..)
            .and_then(|tail| tail.chars().next());
        !(starts_word && before.is_some_and(is_word_char))
            && !(ends_word && after.is_some_and(is_word_char))
    })
}

static TREES: AtomicUsize = AtomicUsize::new(0);

pub struct Tree(PathBuf);

impl Tree {
    pub fn new() -> Tree {
        let id = TREES.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("spur-rules-{}-{id}", std::process::id()));
        assert!(
            !root.exists() || fs::remove_dir_all(&root).is_ok(),
            "{root:?} can be cleared"
        );
        assert!(fs::create_dir_all(&root).is_ok(), "{root:?} can be made");
        Tree(root)
    }

    pub fn root(&self) -> &Path {
        &self.0
    }

    pub fn write(&self, relative: &str, contents: &str) -> &Tree {
        let path = self.0.join(relative);
        assert!(fs::create_dir_all(path.parent().unwrap_or(&self.0)).is_ok());
        assert!(
            fs::write(path, contents).is_ok(),
            "{relative} can be written"
        );
        self
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let removed = fs::remove_dir_all(&self.0);
        if !std::thread::panicking() {
            assert!(removed.is_ok(), "{:?} can be removed: {removed:?}", self.0);
        }
    }
}
