use super::tools::{self, Signer};
use super::{Refusal, https};
use std::{
    env, fs,
    os::unix::{fs::DirBuilderExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{self, Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    // why: the running copy isn't one this code can replace: not an app bundle, run by macOS from a translocated copy, or without a Developer ID signature to match.
    Unsupported,
    Download(Refusal),
    Unpacked,
    Untrusted,
    WrongVersion,
    Unmoved,
    Interrupted,
}

pub struct App {
    bundle: PathBuf,
    signer: Signer,
}

impl App {
    pub fn running() -> Result<Self, Stop> {
        let exe = env::current_exe().map_err(|_error| Stop::Unsupported)?;
        let folders = exe.ancestors().skip(1).take(2).map(Path::file_name);
        if !folders.eq(["MacOS", "Contents"].map(|name| Some(name.as_ref()))) {
            return Err(Stop::Unsupported);
        }
        Self::at(exe.ancestors().nth(3).ok_or(Stop::Unsupported)?)
    }

    pub fn at(bundle: &Path) -> Result<Self, Stop> {
        // why: macOS runs a quarantined app that was never moved from a random read-only copy of itself; replacing that copy would change nothing the person can find.
        let translocated = bundle
            .components()
            .any(|part| part.as_os_str() == "AppTranslocation");
        let app = bundle.extension().is_some_and(|kind| kind == "app");
        if !bundle.is_absolute() || !app || translocated {
            return Err(Stop::Unsupported);
        }
        let signer = tools::signer(bundle).ok_or(Stop::Unsupported)?;
        Ok(Self {
            bundle: bundle.to_path_buf(),
            signer,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installed {
    pub bundle: PathBuf,
    // why: the folder the copy that was replaced now sits in; the process still running from it needs it until it quits.
    pub replaced: PathBuf,
}

// why: downloads the archive, checks the app inside it, and puts that app where the running one is. The running process keeps going from the copy that was moved aside, until `relaunch` and a quit.
pub fn install(
    app: &App,
    archive: &str,
    version: &str,
    cancelled: &dyn Fn() -> bool,
) -> Result<Installed, Stop> {
    if !https(archive) {
        return Err(Stop::Download(Refusal::Refused));
    }
    let staging = staging(&app.signer.identifier)?;
    let moved = fetch(app, archive, version, &staging, cancelled)
        .and_then(|new| swap(&app.bundle, &new, &staging));
    match moved {
        Ok(()) => Ok(Installed {
            bundle: app.bundle.clone(),
            replaced: staging,
        }),
        Err(stop) => {
            // why: with the app in its place, nothing in the folder is needed. Without it, the folder holds the only copy, and it stays.
            if app.bundle.exists() {
                let _removed = fs::remove_dir_all(&staging);
            }
            Err(stop)
        }
    }
}

// why: a new folder only this user can read, in their own temporary folder, which is on the volume most apps are on, so the swap is two renames. A folder that already exists is someone else's and is never used.
fn staging(identifier: &str) -> Result<PathBuf, Stop> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis());
    let folder = env::temp_dir().join(format!("{identifier}-update-{}-{now}", process::id()));
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&folder)
        .map_err(|_error| Stop::Unpacked)?;
    Ok(folder)
}

fn fetch(
    app: &App,
    archive: &str,
    version: &str,
    staging: &Path,
    cancelled: &dyn Fn() -> bool,
) -> Result<PathBuf, Stop> {
    let zip = staging.join("update.zip");
    let unpacked = staging.join("new");
    tools::download(archive, &zip, cancelled)?;
    tools::listed(&zip, &staging.join("entries.txt"), cancelled)?;
    tools::unpack(&zip, &unpacked, cancelled)?;
    let new = only_app(&unpacked)?;
    tools::trusted(&new, &app.signer, cancelled)?;
    // why: the feed named a version newer than the one running, and the app inside must be that version, so an older release is never installed in its name.
    if tools::version(&new, cancelled)? != version {
        return Err(Stop::WrongVersion);
    }
    Ok(new)
}

fn only_app(folder: &Path) -> Result<PathBuf, Stop> {
    let mut apps = fs::read_dir(folder)
        .map_err(|_error| Stop::Unpacked)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "app"));
    let (Some(app), None) = (apps.next(), apps.next()) else {
        return Err(Stop::Unpacked);
    };
    match fs::symlink_metadata(&app) {
        Ok(kind) if kind.is_dir() => Ok(app),
        Ok(_) | Err(_) => Err(Stop::Unpacked),
    }
}

// why: the running copy moves aside and the new one takes its path. If the new one can't be moved in, the old one goes back, so the app is never left missing.
fn swap(bundle: &Path, new: &Path, staging: &Path) -> Result<(), Stop> {
    let aside = staging.join("replaced.app");
    fs::rename(bundle, &aside).map_err(|_error| Stop::Unmoved)?;
    fs::rename(new, bundle).map_err(|_error| {
        let _restored = fs::rename(&aside, bundle);
        Stop::Unmoved
    })
}

// why: runs once this process has quit, or after ten seconds of waiting for it: it removes the copy that was replaced and opens the new one. Its three values are passed as arguments, never written into the script.
const RELAUNCH: &str = r#"n=0
while /bin/kill -0 "$1" 2>/dev/null && [ "$n" -lt 100 ]; do /bin/sleep 0.1; n=$((n+1)); done
/bin/rm -rf -- "$3"
exec /usr/bin/open "$2""#;

// why: the caller quits after this; the helper is in a process group of its own so nothing that ends this app ends it too.
pub fn relaunch(installed: &Installed) -> Result<(), Stop> {
    Command::new("/bin/sh")
        .args(["-c", RELAUNCH, "relaunch", &process::id().to_string()])
        .arg(&installed.bundle)
        .arg(&installed.replaced)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map(|_helper| ())
        .map_err(|_error| Stop::Interrupted)
}
