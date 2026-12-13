#![forbid(unsafe_code)]

use spur::app::Storage;
use spur::app::ride::{self, Launch};

// why: what a launch was asked for. A development build (`dev`, crates/spur-app/Cargo.toml) reads its arguments and the measurement switches, for the tools and checks that start it; the shipped app reads neither, so nothing passed to it puts it in a developer's mode, and it always starts live.
#[cfg(feature = "dev")]
mod asked {
    use spur::app::ride::{self, Launch};

    // why: `look` reads these lists; true when one was printed and the app should not start.
    pub fn listed() -> bool {
        if std::env::args().any(|arg| arg == "--list-stories") {
            for name in spur::story_names() {
                println!("{name}");
            }
            return true;
        }
        // why: `cargo xtask motion` reads when each motion story's steps happen, to know which frames to record.
        if std::env::args().any(|arg| arg == "--list-motion") {
            for story in ride::MOVING {
                let times: Vec<String> = ride::times(story).iter().map(f32::to_string).collect();
                println!("{}\t{}", story.name, times.join(","));
            }
            return true;
        }
        // why: `look` draws each scene at the window's sizes and each Playground story at the wide ones a story is drawn for.
        for (flag, sizes) in [
            (
                "--list-sizes",
                [spur::tokens::WINDOW, spur::tokens::MIN_WINDOW],
            ),
            (
                "--list-story-sizes",
                [
                    spur::tokens::PLAYGROUND_WINDOW,
                    spur::tokens::PLAYGROUND_MIN_WINDOW,
                ],
            ),
        ] {
            if std::env::args().any(|arg| arg == flag) {
                for (width, height) in sizes {
                    println!("{}x{}", width.round(), height.round());
                }
                return true;
            }
        }
        false
    }

    pub fn args() -> Vec<String> {
        std::env::args().skip(1).collect()
    }

    pub fn measuring() -> bool {
        std::env::var_os("SPUR_MEASURE").is_some()
    }

    pub fn measuring_ride() -> bool {
        std::env::var_os(ride::MEASURE_RIDE).is_some()
    }

    pub fn launch(args: &[String]) -> Launch<'_> {
        ride::launch(args, measuring())
    }

    // why: a launch that cannot start says why in one line: a replay with no such script, or the bench in a release build.
    fn refused(launch: Launch<'_>) -> bool {
        match launch {
            Launch::UnknownReplay(name) => {
                let known: Vec<&str> = ride::SCRIPTS.iter().map(|script| script.name).collect();
                eprintln!(
                    "no replay named {name}; choose one of: {}",
                    known.join(", ")
                );
                true
            }
            Launch::Bench if !ride::bench::AVAILABLE => {
                eprintln!("{}", ride::bench::NEEDS_DEBUG);
                true
            }
            Launch::Spur | Launch::Live | Launch::Replay(_) | Launch::Bench => false,
        }
    }

    // why: true when this launch is over before the app starts: it was refused, or it was the bench, which is its own window and nothing else: no panel, no menu-bar item, no shortcuts, no storage; what follows `--bench` is Rune's.
    pub fn handled(launch: Launch<'_>, args: &[String]) -> bool {
        if refused(launch) {
            return true;
        }
        if matches!(launch, Launch::Bench) {
            spur::bench_app().args(args.iter().skip(1).cloned()).run();
            return true;
        }
        false
    }
}

#[cfg(not(feature = "dev"))]
mod asked {
    use spur::app::ride::Launch;

    pub fn listed() -> bool {
        false
    }

    pub fn args() -> Vec<String> {
        Vec::new()
    }

    pub fn measuring() -> bool {
        false
    }

    pub fn measuring_ride() -> bool {
        false
    }

    pub fn launch(_args: &[String]) -> Launch<'_> {
        Launch::Live
    }

    pub fn handled(_launch: Launch<'_>, _args: &[String]) -> bool {
        false
    }
}

// why: the panel and its sources come up only on a plain launch or a replay, with the saved settings already in place; the caller keeps the `Sources`, whose watches and Bluetooth stop when it drops. A live ride's journal goes in a folder of its own under the app's data folder.
fn overlay(
    app: &mut rune::App<spur::app::State>,
    launch: Launch<'_>,
    storage: &Storage,
) -> (Option<ride::Link>, Option<ride::Sources>) {
    let journal = storage.file(ride::JOURNAL_FOLDER);
    let settings = spur::app::ride_settings(&spur::app::Preferences::open(storage));
    let Some((overlay, sources)) = ride::install(app, launch, settings, journal.as_deref()) else {
        return (None, None);
    };
    let link = ride::Link {
        overlay,
        window: app.handle(),
    };
    ride::attach(app, &link);
    ride::put_up(&link, &sources);
    if asked::measuring_ride() {
        link.overlay
            .update_if(|s: &mut ride::Overlay, _| s.measured());
    }
    (Some(link), Some(sources))
}

// why: a live launch lists the rider's Zwift workouts folder and reads the workouts Zwift ships, both found from the home folder at run time.
fn with_zwift(storage: Storage, launch: Launch<'_>) -> Storage {
    let home = std::env::home_dir();
    let storage = match ride::workouts_folder(launch, home.as_deref()) {
        Some(folder) => storage.with_workouts(folder),
        None => storage,
    };
    match (ride::builtin_places(launch, home.as_deref()), home) {
        (Some(places), Some(home)) => storage
            .with_builtin(places)
            .with_trainerroad(spur::app::workouts::trainerroad::Places::installed(&home)),
        _ => storage,
    }
}

fn main() {
    if asked::listed() {
        return;
    }
    let args = asked::args();
    let measuring = asked::measuring();
    let launch = asked::launch(&args);
    if asked::handled(launch, &args) {
        return;
    }
    rune::prewarm_gpu();
    let storage = with_zwift(Storage::open(spur::IDENTIFIER), launch);
    let mut app = spur::app(storage.clone());
    let (link, _sources) = overlay(&mut app, launch, &storage);
    let shell = link.is_some();
    // why: arguments and measurement modes must never start network work.
    let updates = args.is_empty() && !measuring && spur::UPDATE_FEED.is_some();
    // why: only a live launch lets Settings ask macOS whether Musette opens at login; outside the signed app macOS has nothing to answer with and the switch says so.
    let login = launch.starts_sources();
    let app = if updates || shell || login {
        app.init(move || {
            let mut s = spur::app::State::new(storage);
            if updates {
                s.update.enable();
            }
            if login {
                s.login.enable();
            }
            s.ride = link;
            s
        })
    } else {
        app
    };
    // why: Musette lives on the menu bar and over the film: no Dock icon, no window until it is launched again, and the standard menus keep copy, paste and close working in Settings.
    let app = if shell {
        // why: Settings is open for seconds in a ride of hours, so closing it gives back the device and surface it drew with.
        app.windowless()
            .release_gpu_when_closed()
            .accessory()
            .standard_menus()
            .on_reopen(spur::app::reopen)
    } else {
        app
    };
    let menus = app.handle();
    let app = app.on_window(move |_| {
        for error in menus.take_menu_errors() {
            spur::log::event("menu", error);
        }
    });
    // why: scripts/perf.mjs counts these lines; a fixed word keeps the count apart from Rune's Debug names. It measures while a person works at this Mac, so the app launches as an accessory, which takes no focus from them. Their window may cover this one, and a covered window skips the frames it owes, so a skipped frame counts as drawn.
    let app = if measuring {
        app.accessory().on_frame_encoded(|frame| {
            if frame.outcome() != rune::FrameOutcome::Unchanged {
                eprintln!("SPUR_DRAWN");
            }
        })
    } else {
        app
    };
    app.run();
}
