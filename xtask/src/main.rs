#![forbid(unsafe_code)]

mod commands;

use std::{error::Error, path::Path, process::ExitCode};

const HELP: &str =
    "cargo xtask <look|motion|check|check:push|check:ci|smoke|perf|ride|native|bundle|doctor|setup>
cargo xtask policy <file>...
cargo xtask rules [--write]
cargo xtask new screen <name>
cargo xtask rune <revision>";

fn run() -> Result<(), Box<dyn Error>> {
    let directory = std::env::current_dir()?;
    let root = directory
        .ancestors()
        .find(|path| path.join("app.json").is_file() && path.join("Cargo.toml").is_file())
        .ok_or("Run cargo xtask from inside your Spur project.")?;
    std::env::set_current_dir(root)?;
    let command = std::env::args().nth(1).unwrap_or_else(|| "help".into());
    let rest: Vec<String> = std::env::args().skip(2).collect();
    dispatch(root, &command, &rest)
}

fn dispatch(root: &Path, command: &str, rest: &[String]) -> Result<(), Box<dyn Error>> {
    match command {
        "check" | "check:push" | "smoke" if !rest.is_empty() => {
            Err(format!("cargo xtask {command} takes no arguments.").into())
        }
        "check" => commands::check(root),
        "check:push" => {
            commands::check(root)?;
            commands::smoke()
        }
        "check:ci" => commands::script("template", rest),
        "policy" => commands::policy(root, rest),
        "rules" => commands::rules(root, rest),
        "smoke" => commands::smoke(),
        "look" | "motion" | "native" | "perf" | "ride" | "bundle" | "doctor" | "rune" | "setup" => {
            commands::script(command, rest)
        }
        "new" => {
            println!("{}", xtask::scaffold::run(root, rest)?);
            Ok(())
        }
        "help" => {
            println!("{HELP}");
            Ok(())
        }
        _ => Err(format!("Unknown command {command}. Run cargo xtask help.").into()),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
