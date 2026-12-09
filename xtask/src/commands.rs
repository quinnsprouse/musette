use std::{error::Error, fs, path::Path, process::Command};
use xtask::Rejection;

pub fn run(program: &str, args: &[&str]) -> Result<(), Box<dyn Error>> {
    let status = Command::new(program).args(args).status().map_err(|error| {
        format!("{program} could not start ({error}). Run mise install; mise.toml pins it.")
    })?;
    if !status.success() {
        return Err(format!("{program} {} failed", args.join(" ")).into());
    }
    Ok(())
}

pub fn script(name: &str, rest: &[String]) -> Result<(), Box<dyn Error>> {
    let path = format!("scripts/{name}.mjs");
    let args: Vec<&str> = std::iter::once(path.as_str())
        .chain(rest.iter().map(String::as_str))
        .collect();
    run("node", &args)
}

fn script_tests() -> Result<Vec<String>, Box<dyn Error>> {
    let mut names = Vec::new();
    for entry in fs::read_dir("scripts")? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if let Some(test) = name
            .strip_prefix("test-")
            .and_then(|rest| rest.strip_suffix(".mjs"))
        {
            names.push(format!("test-{test}"));
        }
    }
    names.sort();
    Ok(names)
}

fn lines(rejections: &[Rejection]) -> String {
    let lines: Vec<String> = rejections.iter().map(ToString::to_string).collect();
    lines.join("\n")
}

fn report(rejections: &[Rejection], passed: &str) -> Result<(), Box<dyn Error>> {
    if !rejections.is_empty() {
        return Err(lines(rejections).into());
    }
    println!("{passed}");
    Ok(())
}

const CHECKED: &str = "scripts/checked.mjs";

fn tree() -> Result<String, Box<dyn Error>> {
    let output = Command::new("node").arg(CHECKED).output()?;
    if !output.status.success() {
        return Err(format!("node {CHECKED} failed").into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub fn check(root: &Path) -> Result<(), Box<dyn Error>> {
    // why: the stop hook skips a tree this command passed. The tree is read before the checks, so an edit made while they run isn't recorded as checked.
    let before = tree()?;
    run("cargo", &["fmt", "--all", "--", "--check"]).map_err(|error| {
        format!("{error}: formatting is off. Run cargo fmt --all, then cargo xtask check again.")
    })?;
    run("biome", &["ci"])?;
    // why: --locked, not --offline: a fresh machine has yet to download the crates these checks read.
    run(
        "cargo-deny",
        &["--locked", "check", "bans", "licenses", "sources"],
    )?;
    run("actionlint", &[])?;
    report(&xtask::check_tree(root)?, "Source policies passed")?;
    report(
        &xtask::manifest::check(root)?,
        "Dependency and crate boundaries passed",
    )?;
    xtask::guide::check(root)?;
    println!("The rule table in {} is current", xtask::guide::GUIDE);
    run(
        "cargo",
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--",
            "-D",
            "warnings",
        ],
    )?;
    // why: the shipped app is built without `dev`, which no test or tool builds, so it is linted here or it rots unseen.
    run(
        "cargo",
        &[
            "clippy",
            "--no-default-features",
            "--locked",
            "--",
            "-D",
            "warnings",
        ],
    )?;
    run("cargo", &["test", "--locked", "--workspace"])?;
    for test in script_tests()? {
        script(&test, &[])?;
    }
    script("docs", &[])?;
    if before.is_empty() {
        return Ok(());
    }
    script("checked", &[before])
}

pub fn policy(root: &Path, paths: &[String]) -> Result<(), Box<dyn Error>> {
    if paths.is_empty() {
        return Err("Usage: cargo xtask policy <file>...".into());
    }
    let named = xtask::check_files(root, paths)?;
    let not_covered: Vec<String> = named
        .not_covered
        .iter()
        .map(|(path, reason)| format!("{path} ({reason})"))
        .collect();
    let mut summary = if named.checked.is_empty() {
        "No named file is under the source policy.".to_string()
    } else {
        format!("Checked {}.", named.checked.join(", "))
    };
    if !not_covered.is_empty() {
        summary = format!("{summary} Not covered: {}.", not_covered.join(", "));
    }
    if !named.rejections.is_empty() {
        return Err(format!("{}\n{summary}", lines(&named.rejections)).into());
    }
    println!("Source policies passed. {summary}");
    Ok(())
}

pub fn rules(root: &Path, rest: &[String]) -> Result<(), Box<dyn Error>> {
    match rest {
        [] => {
            println!("{}", xtask::guide::table());
            Ok(())
        }
        [flag] if flag == "--write" => {
            xtask::guide::write(root)?;
            println!("Rewrote the rule table in {}", xtask::guide::GUIDE);
            Ok(())
        }
        _ => Err("Usage: cargo xtask rules [--write]".into()),
    }
}

pub fn smoke() -> Result<(), Box<dyn Error>> {
    script("perf", &["--runs=1".into(), "--smoke".into()])
}
