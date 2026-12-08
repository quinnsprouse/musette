use super::{
    CORE, CRATES, FRAME_MODULE, GALLERY_MODULE, IO_MODULES, Kind, MANIFEST, METRICS, PLATFORM,
    PRINTERS, Place, RECIPES_MODULE, Role, SCREENS_MODULE, SHARED_MODULES, SRC, SUPPORT, TESTS,
    TOKENS_MODULE, TOOLING, UI_MODULE, in_app,
};
use crate::rule::{and_list, code_list};

#[derive(Clone, Copy, Debug)]
pub enum Area {
    Source,
    App,
    Core,
    Platform,
    Tokens,
    Screens,
    ScreenIo,
    Shared,
    Recipes,
    Ui,
    Gallery,
    Frame,
    Printers,
    Metrics,
    Tests,
    Support,
    Crates,
    Members,
    CoreManifest,
    CrateManifests,
    Manifests,
    File(&'static str),
}

fn file_named(place: &Place<'_>, name: &str) -> bool {
    place.path.rsplit('/').next() == Some(name)
}

fn under(place: &Place<'_>, folder: &str) -> bool {
    place
        .path
        .strip_prefix(folder)
        .is_some_and(|rest| rest.starts_with('/'))
}

fn folder(module: &str) -> String {
    format!("`{module}/`")
}

impl Area {
    pub fn covers(&self, place: &Place<'_>) -> bool {
        let module = place.module().unwrap_or_default();
        let first = module.first().copied();
        match self {
            Area::Source => place.kind == Kind::Source,
            Area::App => place.app_file().is_some(),
            Area::Core => place.kind == Kind::Source && place.role == Some(Role::Core),
            Area::Platform => place.role == Some(Role::Platform),
            Area::Tokens => first == Some(TOKENS_MODULE),
            Area::Screens => first == Some(SCREENS_MODULE),
            Area::ScreenIo => matches!(module.as_slice(), [screens, _, io, ..]
                if *screens == SCREENS_MODULE && IO_MODULES.contains(io)),
            Area::Shared => first.is_some_and(|first| SHARED_MODULES.contains(&first)),
            Area::Recipes => first == Some(RECIPES_MODULE),
            Area::Ui => first == Some(UI_MODULE),
            Area::Gallery => matches!(module.as_slice(), [ui, gallery, ..]
                if *ui == UI_MODULE && *gallery == GALLERY_MODULE),
            Area::Frame => first == Some(FRAME_MODULE),
            Area::Printers => place
                .app_file()
                .is_some_and(|file| PRINTERS.contains(&file)),
            Area::Metrics => file_named(place, METRICS),
            Area::Tests => place.kind == Kind::Test,
            Area::Support => place.kind == Kind::Test && file_named(place, SUPPORT),
            Area::Crates => under(place, CRATES),
            Area::Members => under(place, CRATES) || under(place, TOOLING),
            Area::CoreManifest => place.kind == Kind::Manifest && place.role == Some(Role::Core),
            Area::CrateManifests => place.kind == Kind::Manifest && under(place, CRATES),
            Area::Manifests => place.kind == Kind::Manifest,
            Area::File(name) => place.path == *name,
        }
    }

    pub fn describe(&self) -> String {
        match self {
            Area::Source => format!("every crate's `{SRC}/`"),
            Area::App => format!("`{}`", in_app(&[])),
            Area::Core => format!("`{CRATES}/{CORE}/{SRC}`"),
            Area::Platform => format!("`{CRATES}/{PLATFORM}`"),
            Area::Tokens => folder(TOKENS_MODULE),
            Area::Screens => folder(SCREENS_MODULE),
            Area::ScreenIo => format!(
                "a screen's {} and the modules under them",
                code_list(&IO_MODULES)
            ),
            Area::Shared => and_list(&SHARED_MODULES.map(folder)),
            Area::Recipes => folder(RECIPES_MODULE),
            Area::Ui => format!("{} and its folders", folder(UI_MODULE)),
            Area::Gallery => format!("`{UI_MODULE}/{GALLERY_MODULE}/`"),
            Area::Frame => folder(FRAME_MODULE),
            Area::Printers => code_list(&PRINTERS),
            Area::Metrics => format!("a file named `{METRICS}`"),
            Area::Tests => format!("`{CRATES}/*/{TESTS}` and `{TOOLING}/{TESTS}`"),
            Area::Support => format!("a test file named `{SUPPORT}`"),
            Area::Crates => folder(CRATES),
            Area::Members => format!("`{CRATES}/*` and `{TOOLING}`"),
            Area::CoreManifest => format!("`{CRATES}/{CORE}/{MANIFEST}`"),
            Area::CrateManifests => format!("`{CRATES}/*/{MANIFEST}`"),
            Area::Manifests => {
                format!("`{CRATES}/*/{MANIFEST}` and `{TOOLING}/{MANIFEST}`")
            }
            Area::File(name) => format!("`{name}`"),
        }
    }
}
