use super::ride::builtin::Places;
use super::workouts::trainerroad;
use rune::prefs::Prefs;
use std::path::{Path, PathBuf};

const PREFERENCES: &str = "prefs.json";
// why: where Zwift keeps custom workouts, one folder per account number, with downloaded ones beside them; under the home folder.
pub const ZWIFT_WORKOUTS: &str = "Documents/Zwift/Workouts";

// why: `workouts` is Zwift's folder and `builtin` where Zwift keeps the workouts it ships, each set only on a live launch (`ride::workouts_folder`, `ride::builtin_places`), so tests, scenes and checks never read the person's own files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Storage {
    directory: Option<PathBuf>,
    workouts: Option<PathBuf>,
    builtin: Option<Places>,
    trainerroad: Option<trainerroad::Places>,
}

impl Storage {
    pub fn open(app_id: &str) -> Storage {
        // why: Rune picks the folder (RUNE_PREFS_DIR, else Application Support); data lives beside it.
        let directory = Prefs::open(app_id)
            .path()
            .and_then(Path::parent)
            .map(Path::to_path_buf);
        Storage {
            directory,
            workouts: None,
            builtin: None,
            trainerroad: None,
        }
    }

    pub fn memory() -> Storage {
        Storage {
            directory: None,
            workouts: None,
            builtin: None,
            trainerroad: None,
        }
    }

    pub fn at(directory: impl Into<PathBuf>) -> Storage {
        Storage {
            directory: Some(directory.into()),
            workouts: None,
            builtin: None,
            trainerroad: None,
        }
    }

    pub fn file(&self, name: &str) -> Option<PathBuf> {
        self.directory
            .as_ref()
            .map(|directory| directory.join(name))
    }

    pub fn preferences(&self) -> Prefs {
        match self.file(PREFERENCES) {
            Some(path) => Prefs::at(path),
            None => Prefs::memory(),
        }
    }

    pub fn with_workouts(self, folder: impl Into<PathBuf>) -> Storage {
        Storage {
            workouts: Some(folder.into()),
            ..self
        }
    }

    pub fn workouts(&self) -> Option<&Path> {
        self.workouts.as_deref()
    }

    pub fn with_builtin(self, places: Places) -> Storage {
        Storage {
            builtin: Some(places),
            ..self
        }
    }

    pub fn builtin(&self) -> Option<&Places> {
        self.builtin.as_ref()
    }

    pub fn with_trainerroad(self, places: trainerroad::Places) -> Storage {
        Storage {
            trainerroad: Some(places),
            ..self
        }
    }

    pub fn trainerroad(&self) -> Option<&trainerroad::Places> {
        self.trainerroad.as_ref()
    }
}

pub fn zwift_workouts(home: &Path) -> PathBuf {
    home.join(ZWIFT_WORKOUTS)
}
