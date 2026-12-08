#![forbid(unsafe_code)]

use spur::app::Storage;
use spur::app::ride::{self, Launch};

// why: `look` reads these lists; true when one was printed and the app should not start.
fn listed() -> bool {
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
    if std::env::args().any(|arg| arg == "--list-sizes") {
        for (width, height) in [spur::tokens::WINDOW, spur::tokens::MIN_WINDOW] {
            println!("{}x{}", width.round(), height.round());
        }
        return true;
    }
    false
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
    (Some(link), Some(sources))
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

fn main() {
    if listed() {
        return;
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let measuring = std::env::var_os("SPUR_MEASURE").is_some();
    let launch = ride::launch(&args, measuring);
    if refused(launch) {
        return;
    }
    // why: the bench is its own window and nothing else: no panel, no menu-bar item, no shortcuts, no storage; what follows `--bench` is Rune's.
    if matches!(launch, Launch::Bench) {
        spur::bench_app().args(args.into_iter().skip(1)).run();
        return;
    }
    rune::prewarm_gpu();
    let storage = Storage::open(spur::IDENTIFIER);
    // why: a live launch lists Zwift's own workouts folder, found from the home folder at run time.
    let storage = match ride::workouts_folder(launch, std::env::home_dir().as_deref()) {
        Some(folder) => storage.with_workouts(folder),
        None => storage,
    };
    let mut app = spur::app(storage.clone());
    let (link, _sources) = overlay(&mut app, launch, &storage);
    let shell = link.is_some();
    // why: arguments and measurement modes must never start network work.
    let updates = args.is_empty() && !measuring && spur::UPDATE_FEED.is_some();
    let app = if updates || shell {
        app.init(move || {
            let mut s = spur::app::State::new(storage);
            if updates {
                s.update.enable();
            }
            s.ride = link;
            s
        })
    } else {
        app
    };
    // why: Musette lives on the menu bar and over the film: no Dock icon, no window until it is launched again, and the standard menus keep copy, paste and close working in Settings.
    let app = if shell {
        app.windowless()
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
