use crate::layout::{Area, Place};
use crate::rule::{Family, Found, Rule, Scope, code_list};

pub const MAX_LINES: usize = 300;
const KEPT_COMMENTS: [&str; 2] = ["// why:", "// SAFETY:"];

const EVERY_FILE: Scope = Scope {
    within: &[Area::Source, Area::Tests],
    except: &[],
};

pub(crate) const COMMENTS: Rule = Rule {
    id: "comments",
    rejects: || {
        format!(
            "Line comments other than {}, doc comments and block comments",
            code_list(&KEPT_COMMENTS)
        )
    },
    scope: EVERY_FILE,
    message: || {
        "Comments other than `// why:` and `// SAFETY:` become outdated as code changes. Use a name or a type instead. Keep `// why:` for a constraint the code can't show, as crates/spur-app/src/screens/workouts/service/folder.rs does.".into()
    },
    example: &["crates/spur-app/src/screens/workouts/service/folder.rs"],
    shows: &["// why:"],
    reason: None,
};

pub(crate) const FILE_LENGTH: Rule = Rule {
    id: "file-length",
    rejects: || format!("Files over {MAX_LINES} lines"),
    scope: EVERY_FILE,
    message: || {
        "This file is too long to read in full. Split it by responsibility into sibling modules, as crates/spur-app/src/screens/workouts/view.rs builds the sidebar and header and combines list.rs and detail.rs.".into()
    },
    example: &["crates/spur-app/src/screens/workouts/view.rs"],
    shows: &["sidebar", "header", "list", "detail"],
    reason: None,
};

pub(crate) const FAMILY: Family = Family {
    name: "Text",
    rules: &[&COMMENTS, &FILE_LENGTH],
};

pub(crate) fn check(place: &Place<'_>, source: &str, found: &mut Found) {
    let lines = source.lines().count();
    if lines > MAX_LINES {
        found.add(
            &FILE_LENGTH,
            place,
            None,
            format!("{lines} lines, over {MAX_LINES}"),
        );
    }
    for (number, line) in (1..).zip(source.lines()) {
        let line = line.trim_start();
        let kept = KEPT_COMMENTS.iter().any(|prefix| line.starts_with(prefix));
        if (line.starts_with("//") && !kept) || line.starts_with("/*") {
            found.add(&COMMENTS, place, Some(number), String::new());
        }
    }
}
