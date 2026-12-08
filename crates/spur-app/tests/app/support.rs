use rune::{Env, Key, KeyEvent, Mods, Runtime};
use spur::app::Storage;
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

pub type State = spur::app::State;

const QUIET_FRAMES: usize = 3;
const MAX_FRAMES: usize = 500;
const MAX_WAITS: usize = 2000;
const PAUSE: Duration = Duration::from_millis(1);

pub fn launch(storage: Storage, size: (f32, f32)) -> Runtime<State> {
    let mut rt = spur::app(storage).headless_runtime(size, Env::new(false, 1.0));
    rt.frame(0.0);
    settle(&mut rt);
    rt
}

pub fn runtime(scene: &str, dark: bool, size: (f32, f32)) -> Runtime<State> {
    let apply = spur::spec()
        .scenes
        .iter()
        .find(|(name, _)| *name == scene)
        .map(|&(_, apply)| apply);
    assert!(apply.is_some(), "no scene named {scene}");
    let mut rt = spur::app(Storage::memory()).headless_runtime(size, Env::new(dark, 1.0));
    if let Some(apply) = apply {
        rt.update(move |state, _| apply(state));
    }
    rt.frame(0.0);
    rt
}

pub fn rect(rt: &Runtime<State>, key: &str) -> Option<[f32; 4]> {
    rt.elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some(key))
        .map(|element| element.rect)
}

pub fn settle(rt: &mut Runtime<State>) {
    let mut quiet: usize = 0;
    let settled = (0..MAX_FRAMES).any(|_| {
        rt.frame(0.02);
        if rt.animating || rt.state.is_busy() {
            quiet = 0;
            std::thread::sleep(PAUSE);
        } else {
            quiet = quiet.saturating_add(1);
        }
        quiet == QUIET_FRAMES
    });
    assert!(settled, "the app never settled: animating {}", rt.animating);
}

pub fn wait_until(mut done: impl FnMut() -> bool) -> bool {
    (0..MAX_WAITS).any(|_| {
        let finished = done();
        if !finished {
            std::thread::sleep(PAUSE);
        }
        finished
    })
}

pub fn each_frame(rt: &mut Runtime<State>, frames: usize, mut check: impl FnMut(&Runtime<State>)) {
    for _ in 0..frames {
        rt.frame(0.02);
        check(rt);
        std::thread::sleep(PAUSE);
    }
}

pub fn press(rt: &mut Runtime<State>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

pub fn command(rt: &mut Runtime<State>, key: char) {
    rt.key(KeyEvent {
        key: Key::Command(key),
        mods: Mods {
            cmd: true,
            ..Mods::default()
        },
    });
    settle(rt);
}

pub fn click(rt: &mut Runtime<State>, key: &str) {
    let point = rt.find(key);
    assert!(point.is_some(), "nothing keyed {key} to click");
    let (x, y) = point.unwrap_or_default();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

pub fn act(rt: &mut Runtime<State>, key: &str) {
    assert!(
        rt.accessibility_action(key, accesskit::Action::Click, None),
        "{key} refused its click"
    );
    settle(rt);
}

pub fn type_into(rt: &mut Runtime<State>, key: &str, value: &str) {
    assert!(rt.accessibility_action(
        key,
        accesskit::Action::SetValue,
        Some(accesskit::ActionData::Value(value.into()))
    ));
}

pub fn pick(rt: &mut Runtime<State>, key: &str, item: &str) {
    act(rt, key);
    assert!(rt.resolve_popup(Some(item)).is_ok(), "{key} has no {item}");
    settle(rt);
}

pub fn choose<T: Copy + PartialEq>(rt: &mut Runtime<State>, key: &str, options: &[T], option: T) {
    let position = options.iter().position(|candidate| *candidate == option);
    assert!(position.is_some(), "{key} does not offer that option");
    let item = position.map(|position| position.to_string());
    pick(rt, key, &item.unwrap_or_default());
}

pub fn focused(rt: &Runtime<State>) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|element| element.focused)
        .and_then(|element| element.key)
}

pub fn is_disabled(rt: &Runtime<State>, key: &str) -> bool {
    let tree = rt.accessibility_tree();
    let node = tree
        .nodes
        .iter()
        .find(|(_, node)| node.author_id() == Some(key));
    assert!(node.is_some(), "no control keyed {key}");
    node.is_some_and(|(_, node)| node.is_disabled())
}

pub struct Folder(PathBuf);

// why: tests in one binary run on parallel threads, so each folder takes the next number and two tests that pick the same name never share one.
static FOLDERS: AtomicUsize = AtomicUsize::new(0);

impl Folder {
    pub fn new(name: &str) -> Folder {
        let number = FOLDERS.fetch_add(1, Ordering::Relaxed);
        let unique = format!("spur-{name}-{}-{number}", std::process::id());
        let path = std::env::temp_dir().join(unique);
        let cleared = fs::remove_dir_all(&path);
        assert!(
            cleared
                .as_ref()
                .map_or_else(|error| error.kind() == io::ErrorKind::NotFound, |()| true),
            "{path:?} can be cleared: {cleared:?}"
        );
        assert!(fs::create_dir_all(&path).is_ok(), "{path:?} can be made");
        Folder(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    pub fn write(&self, name: &str, contents: &str) {
        assert!(
            fs::write(self.file(name), contents).is_ok(),
            "{name} can be written"
        );
    }

    pub fn read(&self, name: &str) -> String {
        let read = fs::read_to_string(self.file(name));
        assert!(read.is_ok(), "{name} can be read: {read:?}");
        read.unwrap_or_default()
    }

    pub fn storage(&self) -> Storage {
        Storage::at(&self.0)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let removed = fs::remove_dir_all(&self.0);
        if !std::thread::panicking() {
            assert!(removed.is_ok(), "{:?} can be removed: {removed:?}", self.0);
        }
    }
}
