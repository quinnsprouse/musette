use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};
use xtask::layout::{self, MANIFEST, SCREEN_FILES};
use xtask::whole::{Screens, screen_errors};

pub const NAME: &str = "scaffold_probe";

pub fn registered_in() -> Vec<String> {
    let mut sites = vec![layout::screen_list(), layout::app_tests_main()];
    sites.sort();
    sites
}

pub fn screen_folder(name: &str) -> String {
    format!("{}/{name}", layout::screens())
}

pub fn screen_files(name: &str) -> Vec<String> {
    let mut files: Vec<String> = SCREEN_FILES
        .iter()
        .map(|file| format!("{}/{file}", screen_folder(name)))
        .collect();
    files.push(format!("{}/{name}.rs", layout::app_tests()));
    files.sort();
    files
}

fn copied() -> [String; 4] {
    [
        MANIFEST.into(),
        layout::app_manifest(),
        layout::screens(),
        layout::app_tests(),
    ]
}

pub type Snapshot = BTreeMap<String, String>;

pub fn repository() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap_or(Path::new(env!("CARGO_MANIFEST_DIR")))
}

fn copy(from: &Path, to: &Path) {
    if from.is_dir() {
        assert!(fs::create_dir_all(to).is_ok(), "{to:?} can be made");
        for entry in fs::read_dir(from).into_iter().flatten().flatten() {
            copy(&entry.path(), &to.join(entry.file_name()));
        }
    } else {
        assert!(fs::create_dir_all(to.parent().unwrap_or(to)).is_ok());
        assert!(fs::copy(from, to).is_ok(), "{from:?} copies");
    }
}

fn walk(root: &Path, directory: &Path, files: &mut Snapshot) {
    for entry in fs::read_dir(directory).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(root, &path, files);
        } else if let Ok(relative) = path.strip_prefix(root) {
            let text = fs::read_to_string(&path).unwrap_or_default();
            files.insert(relative.to_string_lossy().replace('\\', "/"), text);
        }
    }
}

pub struct Project(PathBuf);

static COPIES: AtomicUsize = AtomicUsize::new(0);

impl Project {
    pub fn copy() -> Project {
        let number = COPIES.fetch_add(1, Ordering::Relaxed);
        let id = std::process::id();
        let root = std::env::temp_dir().join(format!("spur-scaffold-{id}-{number}"));
        let cleared = fs::remove_dir_all(&root);
        assert!(
            cleared
                .as_ref()
                .map_or_else(|error| error.kind() == io::ErrorKind::NotFound, |()| true),
            "{root:?} can be cleared: {cleared:?}"
        );
        for relative in copied() {
            copy(&repository().join(&relative), &root.join(&relative));
        }
        Project(root)
    }

    pub fn root(&self) -> &Path {
        &self.0
    }

    pub fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.0.join(relative)).unwrap_or_default()
    }

    pub fn write(&self, relative: &str, contents: &str) {
        let path = self.0.join(relative);
        assert!(fs::create_dir_all(path.parent().unwrap_or(&self.0)).is_ok());
        assert!(
            fs::write(path, contents).is_ok(),
            "{relative} can be written"
        );
    }

    pub fn replace(&self, relative: &str, from: &str, to: &str) {
        let source = self.read(relative);
        assert!(source.contains(from), "{relative} has no {from:?}");
        self.write(relative, &source.replace(from, to));
    }

    pub fn snapshot(&self) -> Snapshot {
        let mut files = Snapshot::new();
        walk(&self.0, &self.0, &mut files);
        files
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let removed = fs::remove_dir_all(&self.0);
        if !std::thread::panicking() {
            assert!(removed.is_ok(), "{:?} can be removed: {removed:?}", self.0);
        }
    }
}

pub fn created(before: &Snapshot, after: &Snapshot) -> Vec<String> {
    assert!(
        before.keys().all(|path| after.contains_key(path)),
        "a file was removed"
    );
    after
        .keys()
        .filter(|path| !before.contains_key(*path))
        .cloned()
        .collect()
}

pub fn edited(before: &Snapshot, after: &Snapshot) -> Vec<String> {
    before
        .iter()
        .filter(|(path, text)| after.get(*path) != Some(text))
        .map(|(path, _)| path.clone())
        .collect()
}

pub fn sorted(paths: &[String]) -> Vec<String> {
    let mut paths = paths.to_vec();
    paths.sort();
    paths
}

pub fn assert_registered(project: &Project, names: &[&str]) {
    let screens = Screens::read(project.root());
    assert!(screens.is_ok(), "{:?}", screens.err());
    let Ok(screens) = screens else {
        return;
    };
    for name in names {
        assert!(screens.folders.contains_key(*name), "{name} has no folder");
    }
    let errors = screen_errors(&screens);
    assert!(matches!(errors.as_deref(), Ok([])), "{errors:?}");
}
