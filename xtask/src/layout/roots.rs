use super::Member;
use std::{fs, io, path::Path};

// why: the targets Cargo builds without being told, each a crate root; a target whose manifest gives it a `path` is added by the forbid-unsafe check, which reads the manifest.
pub const ROOT_SHAPES: [&str; 11] = [
    "src/lib.rs",
    "src/main.rs",
    "src/bin/*.rs",
    "src/bin/*/main.rs",
    "build.rs",
    "tests/*.rs",
    "tests/*/main.rs",
    "examples/*.rs",
    "examples/*/main.rs",
    "benches/*.rs",
    "benches/*/main.rs",
];

fn fits(pattern: &str, name: &str) -> bool {
    match pattern.split_once('*') {
        Some((before, after)) => {
            name.len() > before.len().saturating_add(after.len())
                && name.starts_with(before)
                && name.ends_with(after)
        }
        None => pattern == name,
    }
}

fn expand(root: &Path, base: &str, shape: &[&str], found: &mut Vec<String>) -> io::Result<()> {
    let Some((first, rest)) = shape.split_first() else {
        if root.join(base).is_file() {
            found.push(base.to_string());
        }
        return Ok(());
    };
    let directory = root.join(base);
    if !directory.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(directory)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if fits(first, &name) {
            expand(root, &format!("{base}/{name}"), rest, found)?;
        }
    }
    Ok(())
}

pub fn roots(root: &Path, member: &Member) -> io::Result<Vec<String>> {
    let mut found = Vec::new();
    for shape in ROOT_SHAPES {
        let parts: Vec<&str> = shape.split('/').collect();
        expand(root, &member.dir, &parts, &mut found)?;
    }
    found.sort();
    found.dedup();
    Ok(found)
}
