#![forbid(unsafe_code)]

use std::{
    env,
    error::Error,
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};

fn field<'a>(config: &'a serde_json::Value, key: &str) -> Result<&'a str, String> {
    config
        .get(key)
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| format!("app.json needs a string {key}"))
}

fn check(key: &str, value: &str, valid: bool, rule: &str) -> Result<(), String> {
    if valid {
        Ok(())
    } else {
        Err(format!("app.json {key} {value:?} must be {rule}"))
    }
}

fn numbers(value: &str, parts: usize) -> bool {
    let split: Vec<&str> = value.split('.').collect();
    split.len() == parts
        && split
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
}

fn main() -> Result<(), Box<dyn Error>> {
    let config: serde_json::Value = serde_json::from_str(&fs::read_to_string("../../app.json")?)?;
    let name = field(&config, "name")?;
    let identifier = field(&config, "identifier")?;
    let minimum = field(&config, "minimum_macos")?;
    let plain = |value: &str, allowed: fn(&char) -> bool| value.chars().all(|c| allowed(&c));
    check(
        "name",
        name,
        name.starts_with(|c: char| c.is_ascii_alphabetic())
            && plain(name, |c| {
                c.is_ascii_alphanumeric() || matches!(c, ' ' | '-')
            }),
        "letters, digits, spaces and hyphens, starting with a letter",
    )?;
    check(
        "identifier",
        identifier,
        !identifier.is_empty()
            && plain(identifier, |c| {
                c.is_ascii_alphanumeric() || matches!(c, '.' | '-')
            }),
        "letters, digits, dots and hyphens",
    )?;
    let version = field(&config, "version")?;
    check("version", version, numbers(version, 3), "major.minor.patch")?;
    let category = field(&config, "category")?;
    check(
        "category",
        category,
        !category.is_empty()
            && plain(category, |c| {
                c.is_ascii_lowercase() || matches!(c, '.' | '-')
            }),
        "a lowercase LSApplicationCategoryType",
    )?;
    check("minimum_macos", minimum, numbers(minimum, 2), "major.minor")?;
    // why: .cargo/config.toml sets this for every crate the app links; Info.plist claims minimum_macos.
    let target = env::var("MACOSX_DEPLOYMENT_TARGET").unwrap_or_default();
    if target != minimum {
        return Err(format!("app.json minimum_macos is {minimum:?} but MACOSX_DEPLOYMENT_TARGET is {target:?}, so the bundle would claim an OS the binary was not built for. Set the same version in app.json and under [env] in .cargo/config.toml.").into());
    }
    let feed = update_feed(&config)?;
    fs::write(
        PathBuf::from(env::var("OUT_DIR")?).join("identity.rs"),
        format!(
            "pub const TITLE: &str = {name:?};\npub const IDENTIFIER: &str = {identifier:?};\npub const VERSION: &str = {version:?};\npub const UPDATE_FEED: Option<&str> = {feed:?};\n"
        ),
    )?;
    println!("cargo:rerun-if-changed=../../app.json");
    println!("cargo:rerun-if-env-changed=MACOSX_DEPLOYMENT_TARGET");
    icons(&PathBuf::from(env::var("OUT_DIR")?).join("icons.rs"))
}

// why: docs/agents/ASSETS.md requires every icon's provenance, so an SVG that sources.json doesn't name fails the build.
fn provenance(folder: &Path) -> Result<serde_json::Value, Box<dyn Error>> {
    let sources: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(folder.join("sources.json"))?)?;
    sources
        .get("icons")
        .filter(|icons| icons.is_object())
        .cloned()
        .ok_or_else(|| "assets/icons/sources.json needs an \"icons\" object".into())
}

// why: Rune scales an icon by `Icon::view` alone, so the view box must come from the SVG it draws, and the name and static follow its file name.
fn icons(out: &Path) -> Result<(), Box<dyn Error>> {
    let folder = Path::new(&env::var("CARGO_MANIFEST_DIR")?).join("../../assets/icons");
    let sources = provenance(&folder)?;
    let mut files: Vec<PathBuf> = fs::read_dir(&folder)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<_, _>>()?;
    files.retain(|path| path.extension().is_some_and(|extension| extension == "svg"));
    files.sort();
    let mut source = String::from("use rune::Icon;\n");
    for path in files {
        let name = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or_else(|| format!("{} has no usable name", path.display()))?;
        if sources.get(name).is_none() {
            return Err(format!("assets/icons/{name}.svg has no entry in assets/icons/sources.json; add where it came from").into());
        }
        let view = view_box(&fs::read_to_string(&path)?)
            .ok_or_else(|| format!("{} needs a square viewBox from 0 0", path.display()))?;
        let constant = name.replace('-', "_").to_uppercase();
        writeln!(
            source,
            "pub static {constant}: Icon = Icon {{ name: {name:?}, view: {view:?}, body: include_str!({:?}) }};",
            path.display()
        )?;
    }
    fs::write(out, source)?;
    println!("cargo:rerun-if-changed=../../assets/icons");
    Ok(())
}

fn view_box(svg: &str) -> Option<f32> {
    let (_, rest) = svg.split_once("viewBox=\"")?;
    let (numbers, _) = rest.split_once('"')?;
    let numbers: Vec<f32> = numbers
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    match numbers.as_slice() {
        [x, y, width, height]
            if *x == 0.0 && *y == 0.0 && (width - height).abs() < f32::EPSILON =>
        {
            Some(*width)
        }
        _ => None,
    }
}

fn update_feed(config: &serde_json::Value) -> Result<Option<&str>, String> {
    config
        .get("updates")
        .map(|updates| -> Result<&str, String> {
            let feed = field(updates, "feed")?;
            let download = field(updates, "download")?;
            let archive = updates
                .get("archive")
                .map(|_| field(updates, "archive"))
                .transpose()?;
            let urls = [Some(("feed", feed)), Some(("download", download))]
                .into_iter()
                .chain([archive.map(|url| ("archive", url))])
                .flatten();
            for (key, url) in urls {
                check(
                    key,
                    url,
                    url.strip_prefix("https://").is_some_and(|rest| {
                        !rest.is_empty()
                            && !rest.starts_with('/')
                            && !rest.chars().any(|c| c.is_whitespace() || c.is_control())
                    }),
                    "an HTTPS URL",
                )?;
            }
            for (key, url) in [
                Some(("download", download)),
                archive.map(|url| ("archive", url)),
            ]
            .into_iter()
            .flatten()
            {
                check(
                    key,
                    url,
                    url.contains("{version}"),
                    "a template containing {version}",
                )?;
            }
            Ok(feed)
        })
        .transpose()
}
