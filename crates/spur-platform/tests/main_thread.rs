use objc2::rc::Retained;
use objc2::runtime::AnyClass;
use objc2::{MainThreadMarker, msg_send};
use objc2_app_kit::{
    NSAppearanceCustomization, NSAppearanceNameDarkAqua, NSApplication, NSBackingStoreType, NSView,
    NSWindow, NSWindowStyleMask,
};
use objc2_foundation::{NSDate, NSDefaultRunLoopMode, NSPoint, NSRect, NSRunLoop, NSSize};
use spur_platform::{
    apps::{AppWatch, Wanted, is_running},
    follow::{BATCH_LINES, Follower, LOG_FILE, Start, now_ms},
    glass::{Glass, adopt, keep, solid_asked, worn},
    panel::{PinError, pin_dark},
    screen::{ScreenWatch, menu_bar_height},
    sensors::{SensorError, Sensors, can_use_bluetooth},
    status_item::{MAX_MENU_ROWS, MenuEntry, MenuError, MenuItem, StatusItem, SubEntry},
    watch::Watch,
};
use std::{
    cell::RefCell,
    error::Error,
    fs::{self, OpenOptions},
    io::{self, Write},
    path::Path,
    rc::Rc,
};

const DEADLINE_MS: u64 = 5000;
const TURN_SECONDS: f64 = 0.05;
// why: any of AppKit's numbered glasses other than the standard one, so the change can be read back.
const GLASS: isize = 20;

// why: this target has no harness, so a failed step returns an error from main, which fails `cargo test`.
type Check = Result<(), Box<dyn Error>>;

fn assert_that(holds: bool, what: &str) -> Check {
    if holds { Ok(()) } else { Err(what.into()) }
}

fn main() -> Check {
    let mtm = MainThreadMarker::new().ok_or("not on the main thread")?;
    screen()?;
    apps()?;
    panel(mtm)?;
    glass(mtm)?;
    sensors()?;
    status_item()?;
    watch()?;
    println!("main_thread: all checks passed");
    Ok(())
}

fn screen() -> Check {
    let height = menu_bar_height().map_err(|_off| "off the main thread")?;
    assert_that(height.is_finite() && height >= 0.0, "menu bar height")?;
    assert_that(ScreenWatch::new(|| {}).is_ok(), "screen watch")
}

fn apps() -> Check {
    let made_up = Wanted {
        bundle_ids: &["com.example.musette-test.not-an-app"],
        programs: &["musette-test-not-a-program"],
    };
    assert_that(!is_running(made_up), "a made-up app is not running")?;
    assert_that(AppWatch::new(made_up, |_| {}).is_ok(), "app watch")
}

// why: a borderless window that is never ordered front, so nothing reaches the screen.
fn window(mtm: MainThreadMarker) -> Retained<NSWindow> {
    let _app = NSApplication::sharedApplication(mtm);
    let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(10.0, 10.0));
    // SAFETY: the mask, backing and rect are valid for a borderless window, made on the main thread.
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            mtm.alloc(),
            rect,
            NSWindowStyleMask::Borderless,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    // SAFETY: the test keeps its own reference, so AppKit must not release the window on close.
    unsafe { window.setReleasedWhenClosed(false) };
    window
}

fn panel(mtm: MainThreadMarker) -> Check {
    let window = window(mtm);
    let number = u32::try_from(window.windowNumber())?;
    assert_that(pin_dark(number) == Ok(()), "pinned")?;
    let name = window.appearance().ok_or("no appearance")?.name();
    // SAFETY: AppKit defines this name as a constant string.
    let dark = unsafe { NSAppearanceNameDarkAqua };
    assert_that(name.isEqualToString(dark), "the window is dark aqua")?;
    window.close();
    assert_that(
        pin_dark(u32::MAX) == Err(PinError::NoWindow),
        "an unknown window number is refused",
    )
}

// why: the glass view exists from macOS 26; on an older system there is nothing to dress, and the pill keeps the material Rune gives it.
fn glass(mtm: MainThreadMarker) -> Check {
    assert_that(keep(Glass(GLASS)) == 0, "no panel is adopted yet")?;
    let Some(class) = AnyClass::get(c"NSGlassEffectView") else {
        println!("main_thread: this system has no glass view");
        return Ok(());
    };
    let window = window(mtm);
    // SAFETY: the class is a view class, and `new` returns an instance this test owns.
    let pane: Retained<NSView> = unsafe { msg_send![class, new] };
    let host = NSView::new(mtm);
    host.addSubview(&pane);
    window
        .contentView()
        .ok_or("no content view")?
        .addSubview(&host);
    adopt(u32::try_from(window.windowNumber())?);
    assert_that(
        keep(Glass(GLASS)) == 1,
        "the adopted panel's glass is dressed",
    )?;
    let asked = if solid_asked() {
        Glass::STANDARD
    } else {
        Glass(GLASS)
    };
    assert_that(worn(&pane) == Some(asked), "it wears the glass asked for")?;
    assert_that(keep(Glass(GLASS)) == 1, "asking again changes nothing")?;
    assert_that(worn(&host).is_none(), "a plain view wears none")?;
    window.close();
    adopt(u32::MAX);
    assert_that(
        keep(Glass(GLASS)) == 0,
        "an unknown window has nothing to dress",
    )
}

// why: a test binary has no bundle, so starting is refused before any Bluetooth manager exists. The guard first makes sure of that, so this test can never raise the permission prompt.
fn sensors() -> Check {
    assert_that(
        !can_use_bluetooth(),
        "a test binary has no Bluetooth usage text",
    )?;
    assert_that(
        matches!(Sensors::start(|_| {}), Err(SensorError::NotInBundle)),
        "starting outside a bundle is refused",
    )
}

// why: the item is in the menu bar only for the length of this function and is removed when it drops.
fn status_item() -> Check {
    let chosen = Rc::new(RefCell::new(Vec::new()));
    let into = chosen.clone();
    let item = StatusItem::new(None, "M", move |id| into.borrow_mut().push(id.to_owned()))
        .map_err(|_off| "status item")?;
    let menu = vec![
        MenuEntry::Header("Block 4 of 5".into()),
        MenuEntry::Separator,
        MenuEntry::Item(MenuItem::new("pause", "Pause")),
        MenuEntry::Submenu {
            title: "Position".into(),
            entries: vec![SubEntry::Item(MenuItem::new("top", "Top").checked(true))],
        },
    ];
    assert_that(item.set_menu(&menu).is_ok(), "menu set")?;
    assert_that(item.set_menu(&menu).is_ok(), "the same menu again")?;
    assert_that(item.perform("pause"), "a top-level row performs")?;
    assert_that(item.perform("top"), "a submenu row performs")?;
    assert_that(!item.perform("missing"), "an unknown row does nothing")?;
    assert_that(
        *chosen.borrow() == ["pause", "top"],
        "the callback gets each row's identifier",
    )?;
    let over: Vec<MenuEntry> = (0..=MAX_MENU_ROWS).map(|_| MenuEntry::Separator).collect();
    assert_that(
        item.set_menu(&over) == Err(MenuError::TooManyRows),
        "a menu over the limit is refused",
    )?;
    assert_that(item.perform("pause"), "a refused menu leaves the old one")?;
    drop(item);
    let image = StatusItem::new(Some(b"not an image"), "M", |_| {})
        .map_err(|_off| "status item with bad image")?;
    drop(image);
    Ok(())
}

fn pump_until(mut done: impl FnMut() -> bool) -> bool {
    let deadline = now_ms().saturating_add(DEADLINE_MS);
    let run_loop = NSRunLoop::currentRunLoop();
    while !done() {
        if now_ms() > deadline {
            return false;
        }
        let until = NSDate::dateWithTimeIntervalSinceNow(TURN_SECONDS);
        // SAFETY: the default mode is a constant string.
        run_loop.runMode_beforeDate(unsafe { NSDefaultRunLoopMode }, &until);
    }
    true
}

fn append(path: &Path, bytes: &[u8]) -> io::Result<()> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?
        .write_all(bytes)
}

fn open_descriptors() -> usize {
    fs::read_dir("/dev/fd").map_or(0, Iterator::count)
}

// why: the watch's callback reads one bounded batch into `seen`, as the app's will, so every line comes only from callbacks.
fn arrives(line: &str, seen: &RefCell<Vec<String>>) -> Check {
    assert_that(
        pump_until(|| seen.borrow().iter().any(|text| text == line)),
        line,
    )
}

fn watch() -> Check {
    let folder =
        std::env::temp_dir().join(format!("spur-watch-{}-{}", std::process::id(), now_ms()));
    fs::create_dir_all(&folder)?;
    let log = folder.join(LOG_FILE);
    let backlog: Vec<String> = (0..BATCH_LINES.saturating_mul(2).saturating_add(3))
        .map(|n| format!("[6:00:00] backlog {n}"))
        .collect();
    append(&log, format!("{}\n", backlog.join("\n")).as_bytes())?;
    let baseline = open_descriptors();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let follower = Rc::new(RefCell::new(Follower::new(&folder, Start::Top)));
    let (into, from) = (seen.clone(), follower.clone());
    let watch = Watch::new(&folder, move || {
        let batch = from.borrow_mut().read();
        into.borrow_mut()
            .extend(batch.lines.into_iter().map(|line| line.text));
        batch.more
    })
    .map_err(|error| format!("{error:?}"))?;
    // why: nothing changes on disk here, so the backlog arrives only through the first call and the calls the watch schedules while more is waiting.
    let last = backlog.last().cloned().unwrap_or_default();
    arrives(&last, &seen)?;
    append(&log, b"appended\n")?;
    arrives("appended", &seen)?;
    fs::rename(&log, folder.join("Log (old 1).txt"))?;
    append(&log, b"replacement\n")?;
    arrives("replacement", &seen)?;
    // why: an append changes the file and not its folder, so the second of these lines can come only through the source rebuilt on the replacement; the first can still ride a late folder event from the rename.
    append(&log, b"after replacement\n")?;
    arrives("after replacement", &seen)?;
    append(&log, b"and again\n")?;
    arrives("and again", &seen)?;
    let mut expected = backlog;
    expected
        .extend(["appended", "replacement", "after replacement", "and again"].map(String::from));
    assert_that(*seen.borrow() == expected, "every line once, in order")?;

    drop(follower);
    // why: the watch holds one descriptor for the folder and one for the file, and the closure inside it holds the follower's.
    assert_that(
        open_descriptors() == baseline.saturating_add(3),
        "three descriptors while watching",
    )?;
    drop(watch);
    assert_that(
        pump_until(|| open_descriptors() <= baseline),
        "the watch closed its descriptors",
    )?;
    fs::remove_dir_all(&folder)?;
    Ok(())
}
