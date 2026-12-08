use crate::layout::MANIFEST;
use crate::rule::{Family, Rule};
use crate::rules::FAMILIES;
use std::{collections::BTreeSet, error::Error, fs, path::Path};
use toml::{Table, Value};

pub const GUIDE: &str = "docs/agents/GUARDRAILS.md";
const CLIPPY: &str = "clippy.toml";
const START: &str =
    "<!-- rules:start (generated from the rules in xtask/src by `cargo xtask rules --write`) -->";
const END: &str = "<!-- rules:end -->";
const LINT_TABLE: &str = "| Prevents | Lints |";
const BANS: [(&str, &str); 2] = [("disallowed-macros", "!"), ("disallowed-methods", "")];

fn row(rule: &Rule) -> String {
    let example: Vec<String> = rule
        .example
        .iter()
        .map(|path| format!("`{path}`"))
        .collect();
    format!(
        "| `{}` | {} | {} | {} |",
        rule.id,
        (rule.rejects)(),
        rule.scope.describe(),
        example.join(", ")
    )
}

fn reasons(family: &Family) -> Vec<String> {
    family
        .rules
        .iter()
        .filter_map(|rule| Some(format!("- `{}`: {}", rule.id, rule.reason?)))
        .collect()
}

pub fn table() -> String {
    let mut lines = Vec::new();
    for family in &FAMILIES {
        lines.extend([
            format!("**{}**", family.name),
            String::new(),
            "| Rule | Rejects | Where | Example |".into(),
            "| --- | --- | --- | --- |".into(),
        ]);
        lines.extend(family.rules.iter().map(|rule| row(rule)));
        lines.push(String::new());
        let reasons = reasons(family);
        if !reasons.is_empty() {
            lines.extend(reasons);
            lines.push(String::new());
        }
    }
    lines.join("\n")
}

fn split(guide: &str) -> Option<(&str, &str, &str)> {
    let (before, rest) = guide.split_once(START)?;
    let (block, after) = rest.split_once(END)?;
    Some((before, block, after))
}

fn generated() -> String {
    format!("\n{}\n", table())
}

fn listed(guide: &str) -> BTreeSet<String> {
    guide
        .lines()
        .skip_while(|line| *line != LINT_TABLE)
        .skip(2)
        .take_while(|line| line.starts_with('|'))
        .filter_map(|line| line.split('|').nth(2))
        .flat_map(|cell| cell.split('`').skip(1).step_by(2))
        .map(String::from)
        .collect()
}

// why: a lint group (an entry with a priority) is the base the table's lints sit on, so the guide names it as `tool::group` in its prose rather than in a row.
fn configured(
    cargo: &str,
    clippy: &str,
) -> Result<(BTreeSet<String>, Vec<String>), Box<dyn Error>> {
    let cargo: Table = toml::from_str(cargo)?;
    let mut names = BTreeSet::new();
    let mut groups = Vec::new();
    let lints = cargo
        .get("workspace")
        .and_then(|workspace| workspace.get("lints"));
    for (tool, levels) in lints.and_then(Value::as_table).into_iter().flatten() {
        for (name, level) in levels.as_table().into_iter().flatten() {
            if level.get("priority").is_some() {
                groups.push(format!("{tool}::{name}"));
            } else {
                names.insert(name.clone());
            }
        }
    }
    let clippy: Table = toml::from_str(clippy)?;
    for (key, suffix) in BANS {
        for ban in clippy
            .get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(path) = ban.get("path").and_then(Value::as_str) {
                let name = path.rsplit("::").next().unwrap_or(path);
                names.insert(format!("{name}{suffix}"));
            }
        }
    }
    Ok((names, groups))
}

pub fn lint_errors(guide: &str, cargo: &str, clippy: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let (configured, groups) = configured(cargo, clippy)?;
    let listed = listed(guide);
    let mut errors: Vec<String> = configured
        .difference(&listed)
        .map(|name| format!("`{name}` is set in {MANIFEST} or {CLIPPY} and missing from the table"))
        .collect();
    errors.extend(
        listed
            .difference(&configured)
            .map(|name| format!("`{name}` is in the table and set nowhere")),
    );
    errors.extend(
        groups
            .iter()
            .filter(|group| !guide.contains(&format!("`{group}`")))
            .map(|group| format!("the group `{group}` is never named")),
    );
    Ok(errors)
}

pub fn check(root: &Path) -> Result<(), Box<dyn Error>> {
    let guide = fs::read_to_string(root.join(GUIDE))?;
    let (_, block, _) = split(&guide).ok_or_else(|| {
        format!("{GUIDE} has lost the lines {START} and {END} that hold the rule table. Restore them, then run cargo xtask rules --write.")
    })?;
    if block != generated() {
        return Err(format!("The rule table in {GUIDE} differs from the rules in xtask/src. Run cargo xtask rules --write, which rewrites it from the rule table.").into());
    }
    let cargo = fs::read_to_string(root.join(MANIFEST))?;
    let clippy = fs::read_to_string(root.join(CLIPPY))?;
    let errors = lint_errors(&guide, &cargo, &clippy)?;
    if !errors.is_empty() {
        return Err(format!("The lint table in {GUIDE} under {LINT_TABLE} differs from the lints {MANIFEST} and {CLIPPY} set: {}. Put each lint in the row for what it prevents, and remove a row's name when its lint goes.", errors.join("; ")).into());
    }
    Ok(())
}

pub fn write(root: &Path) -> Result<(), Box<dyn Error>> {
    let guide = fs::read_to_string(root.join(GUIDE))?;
    let (before, _, after) = split(&guide)
        .ok_or_else(|| format!("{GUIDE} needs the lines {START} and {END} to write between."))?;
    fs::write(
        root.join(GUIDE),
        format!("{before}{START}{}{END}{after}", generated()),
    )?;
    Ok(())
}
