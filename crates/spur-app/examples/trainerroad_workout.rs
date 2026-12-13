#![forbid(unsafe_code)]

// why: check a single real installation and one point in a ride without starting Zwift, reading the screen or attaching a trainer. No workout files are generated.
use spur::app::workouts::trainerroad::{Places, lookup};
use spur_core::zone::Ftp;
use std::path::Path;

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let usage = || {
        "Supply a workout name, FTP in watts, elapsed seconds and optionally the folder containing TrainerRoad.app".to_owned()
    };
    let title = args.next().ok_or_else(usage)?;
    let ftp = args
        .next()
        .and_then(|s| s.parse().ok())
        .and_then(Ftp::new)
        .ok_or_else(usage)?;
    let seconds: u64 = args.next().and_then(|s| s.parse().ok()).ok_or_else(usage)?;
    let places = match args.next() {
        Some(folder) => Places::new(Path::new(&folder), Path::new(&folder)),
        None => Places::installed(&std::env::home_dir().ok_or_else(usage)?),
    };
    let workout =
        lookup(&places, &title).ok_or("No unique, supported indoor plan in this installation")?;
    let elapsed = seconds.saturating_mul(1_000);
    let current = workout
        .locate(elapsed)
        .ok_or("Elapsed time is outside the workout")?;
    let into = elapsed.saturating_sub(current.start_ms);
    let watts = current
        .block
        .target_watts_at(into, ftp)
        .ok_or("No power target")?;
    println!(
        "{} · block {} of {} · {watts} W · {} s in this block · {} s left in the workout",
        workout.name(),
        current.index.saturating_add(1),
        workout.len(),
        current.block.ms().saturating_sub(into) / 1_000,
        workout.total_ms().saturating_sub(elapsed) / 1_000,
    );
    Ok(())
}
