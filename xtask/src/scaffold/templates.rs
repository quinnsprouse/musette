use super::Names;
use crate::layout;

const SCREEN: [(&str, &str); 4] = [
    ("mod.rs", include_str!("../../templates/screen/mod.rs")),
    ("view.rs", include_str!("../../templates/screen/view.rs")),
    ("keys.rs", include_str!("../../templates/screen/keys.rs")),
    (
        "scenes.rs",
        include_str!("../../templates/screen/scenes.rs"),
    ),
];

const TEST: &str = include_str!("../../templates/screen/test.rs");

fn render(template: &str, names: &Names) -> String {
    template
        .replace("scaffold_screen", &names.snake)
        .replace("scaffold-screen", &names.kebab)
        .replace("ScaffoldScreen", &names.camel)
        .replace("Scaffold Screen", &names.title)
}

pub(super) fn files(names: &Names) -> Vec<(String, String)> {
    let folder = format!("{}/{}", layout::screens(), names.snake);
    let mut files: Vec<(String, String)> = SCREEN
        .iter()
        .map(|(file, template)| (format!("{folder}/{file}"), render(template, names)))
        .collect();
    files.push((
        format!("{}/{}.rs", layout::app_tests(), names.snake),
        render(TEST, names),
    ));
    files
}
