mod edit;
mod names;
mod project;
mod templates;
mod wiring;
mod write;

pub use names::Names;

use crate::api::app::SCREEN_MACRO;
use crate::layout;
use edit::{apply, rustfmt};
use project::load;
use std::{fmt, path::Path};

const USAGE: &str =
    "Usage: cargo xtask new screen <name>, where <name> is lower snake case, like reports.";
const DATA_GUIDE: &str = "docs/agents/ARCHITECTURE.md#reads-and-writes";

#[derive(Debug)]
pub enum Refusal {
    Name(String),
    Keyword(String),
    Exists(String),
    Taken(String),
    Shape { file: String, expected: String },
    Format(String),
    Io(String),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::Name(reason)
            | Refusal::Keyword(reason)
            | Refusal::Exists(reason)
            | Refusal::Taken(reason)
            | Refusal::Format(reason) => write!(f, "{reason} Nothing was written."),
            Refusal::Shape { file, expected } => write!(
                f,
                "{file} does not match the structure the scaffold expects: {expected}. Nothing was written."
            ),
            Refusal::Io(reason) => f.write_str(reason),
        }
    }
}

pub struct Screen {
    pub names: Names,
    pub created: Vec<String>,
    pub edited: Vec<String>,
}

fn plan(root: &Path, names: &Names) -> Result<Vec<write::Change>, Refusal> {
    let screens = load(root, layout::screen_list())?;
    let tests = load(root, layout::app_tests_main())?;
    project::ensure_free(root, names, &screens, &tests)?;
    let registered = [
        (
            &screens,
            wiring::add_screen(&screens.path, &screens.file, names)?,
        ),
        (
            &tests,
            wiring::add_module(&tests.path, &tests.file, &format!("mod {};", names.snake))?,
        ),
    ];
    let edition = project::edition(root)?;
    let mut changes = Vec::new();
    for (path, template) in templates::files(names) {
        let after = rustfmt(root, &edition, &path, &template)?;
        changes.push(write::Change {
            path,
            before: None,
            after,
        });
    }
    for (site, edits) in registered {
        let after = rustfmt(root, &edition, &site.path, &apply(&site.source, edits))?;
        changes.push(write::Change {
            path: site.path.clone(),
            before: Some(site.source.clone()),
            after,
        });
    }
    Ok(changes)
}

pub fn screen(root: &Path, name: &str) -> Result<Screen, Refusal> {
    let names = Names::parse(name)?;
    let changes = plan(root, &names)?;
    let folder = format!("{}/{}", layout::screens(), names.snake);
    write::all(root, &changes, &folder)?;
    let (created, edited): (Vec<_>, Vec<_>) = changes
        .into_iter()
        .partition(|change| change.before.is_none());
    Ok(Screen {
        names,
        created: created.into_iter().map(|change| change.path).collect(),
        edited: edited.into_iter().map(|change| change.path).collect(),
    })
}

fn role(path: &str, names: &Names) -> String {
    if path == layout::screen_list() {
        format!(
            "the {SCREEN_MACRO}! list: {} => {}",
            names.camel, names.snake
        )
    } else {
        "the test module".into()
    }
}

fn next_steps(names: &Names) -> [String; 10] {
    let folder = format!("{}/{}", layout::screens(), names.snake);
    let camel = &names.camel;
    let rows = format!("{}/screens.rs", layout::app_tests());
    let list = layout::in_app(&[layout::RECIPES_MODULE, "list.rs"]);
    [
        "Next".into(),
        format!("  1. Nothing opens this screen yet. Add an `Action` with its `scope` to `ACTIONS` in the `Screen` impl in `{folder}/mod.rs`"),
        format!("     through the `app::gated` macro, or add a sidebar entry. Have either call `app::show` with `Route::{camel}`."),
        format!("     Once the screen has actions, a modal or quiet controls, add its test `Rows` entry to `SCREENS` in `{rows}`."),
        format!("  2. Build the view in `{folder}/view.rs` from `crate::ui`. For a list, copy `{list}` with its `Selection`,"),
        format!("     and pass the keys to `ui::list_key` from `{folder}/keys.rs`, so the arrow keys, Home, End and Escape work."),
        format!("  3. Add a scene to `SCENES` in `{folder}/scenes.rs` for each state the screen can show."),
        "  4. To load or save, build `crate::jobs::Jobs` from the `waker` passed to `open` and `scene`. Implement".into(),
        format!("     `poll` and `is_busy` in the `Screen` impl, as `{DATA_GUIDE}` describes."),
        "  5. Run cargo xtask look, read the PNGs in .scratch/look, then run cargo xtask check.".into(),
    ]
}

fn report(screen: &Screen) -> String {
    let mut lines = vec![
        format!("Added the {} screen.", screen.names.snake),
        "Created".into(),
    ];
    lines.extend(screen.created.iter().map(|path| format!("  {path}")));
    lines.push("Registered in".into());
    lines.extend(
        screen
            .edited
            .iter()
            .map(|path| format!("  {path:<36}{}", role(path, &screen.names))),
    );
    lines.push(String::new());
    lines.extend(next_steps(&screen.names));
    lines.join("\n")
}

pub fn run(root: &Path, args: &[String]) -> Result<String, String> {
    match args {
        [kind, name] if kind == "screen" => screen(root, name)
            .map(|screen| report(&screen))
            .map_err(|refusal| format!("Can't add screen \"{name}\": {refusal}")),
        [kind, ..] if kind != "screen" => Err(format!("Unknown kind \"{kind}\". {USAGE}")),
        _ => Err(USAGE.into()),
    }
}
