use std::{error::Error, fs, path::Path};

pub type Sources = Vec<(String, String)>;

fn rust_files(root: &Path, directory: &str, found: &mut Sources) -> Result<(), Box<dyn Error>> {
    let mut entries: Vec<String> = fs::read_dir(root.join(directory))?
        .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_, _>>()?;
    entries.sort();
    for name in entries {
        let path = format!("{directory}/{name}");
        if root.join(&path).is_dir() {
            rust_files(root, &path, found)?;
        } else if path.ends_with(".rs") {
            let source = fs::read_to_string(root.join(&path))?;
            found.push((path, source));
        }
    }
    Ok(())
}

pub fn sources(root: &Path, directory: &str) -> Result<Sources, Box<dyn Error>> {
    let mut found = Vec::new();
    if root.join(directory).is_dir() {
        rust_files(root, directory, &mut found)?;
    }
    Ok(found)
}
