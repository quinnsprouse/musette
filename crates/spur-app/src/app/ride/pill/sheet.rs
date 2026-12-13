use super::super::face::{DONE, Lead, Number, PAUSED, Time};
use super::cells::{Cell, finished, workout};
use super::words;
use spur_core::ride::{Finished, FreeRide, NumbersOnly, Phase, Snapshot, WorkoutView};
use spur_core::workout::Plan;
use spur_core::zone::Effort;

// why: the open bar, worked out from the snapshot like the pill: left to right, the countdown, what the block is, the three readings, and how the workout stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    pub lead: Lead,
    pub caption: Caption,
    pub power: Reading,
    pub heart: Reading,
    pub cadence: Reading,
    pub tail: Tail,
    // why: the finish bar of a workout ridden to its end, the one moment the bar hands over part by part.
    pub finish: bool,
    // why: which block of the workout the bar is about, so what belongs to a block (its caption, its targets) is replaced when the block changes and not when a number ticks.
    pub block: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Caption {
    // why: "Next" and the next block's effort icon, in the last seconds before it.
    pub next: Option<Option<Effort>>,
    pub title: String,
    pub detail: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trend {
    Rising,
    Falling,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub number: Number,
    // why: what follows the number, smaller: a target, a unit, a heart-rate zone or "avg".
    pub after: String,
    pub trend: Option<Trend>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    pub text: String,
    pub strong: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tail {
    pub cells: Vec<Cell>,
    pub line: Vec<Words>,
}

fn plain(text: String) -> Words {
    Words {
        text,
        strong: false,
    }
}

fn strong(text: String) -> Words {
    Words { text, strong: true }
}

fn reading(number: Number, after: impl Into<String>) -> Reading {
    Reading {
        number,
        after: after.into(),
        trend: None,
    }
}

fn caption(title: impl Into<String>, detail: impl Into<String>) -> Caption {
    Caption {
        next: None,
        title: title.into(),
        detail: detail.into(),
    }
}

fn block_caption(view: &WorkoutView, paused: bool) -> Caption {
    let name = words::kind_name(view.kind, Some(view.effort));
    let next = view.next.filter(|_| view.inverted && !paused);
    match (paused, next) {
        (true, _) => caption(PAUSED, name),
        (false, Some(next)) => Caption {
            next: Some(next.effort),
            title: words::kind_name(next.kind, next.effort).to_owned(),
            detail: words::next_detail(&next),
        },
        (false, None) => caption(name, words::place(view)),
    }
}

fn trend(view: &WorkoutView) -> Option<Trend> {
    let target = view.target?;
    match target.end_watts.cmp(&target.start_watts) {
        std::cmp::Ordering::Greater => Some(Trend::Rising),
        std::cmp::Ordering::Less => Some(Trend::Falling),
        std::cmp::Ordering::Equal => None,
    }
}

// why: the difference between workout and block time left is whole blocks, so adding it to the block's shown seconds keeps the two in step whatever the rounding.
fn workout_left_shown(view: &WorkoutView) -> u64 {
    let rest_ms = view.workout_left_ms.saturating_sub(view.block_left_ms);
    view.block_left_shown_s.saturating_add(rest_ms / 1_000)
}

fn of_workout(snapshot: &Snapshot, view: &WorkoutView, paused: bool) -> Sheet {
    let power_after = view.target.map_or_else(
        || words::WATTS.to_owned(),
        |target| words::per_target(target.now_watts),
    );
    Sheet {
        lead: Lead::Clock(Time::of(view.block_left_shown_s)),
        caption: block_caption(view, paused),
        power: Reading {
            trend: trend(view),
            ..reading(Number::of(snapshot.power), power_after)
        },
        heart: heart(snapshot),
        cadence: reading(
            Number::of(snapshot.cadence),
            view.cadence_rpm.map(words::per_cadence).unwrap_or_default(),
        ),
        tail: Tail {
            cells: workout(view),
            line: vec![
                plain(words::left(workout_left_shown(view))),
                strong(words::clock_time(view.ends_at_ms)),
            ],
        },
        finish: false,
        block: Some(view.block),
    }
}

fn heart(snapshot: &Snapshot) -> Reading {
    let zone = snapshot.heart_zone.map(|zone| zone.label()).unwrap_or("");
    reading(Number::of(snapshot.heart_rate), zone)
}

fn of_free_ride(snapshot: &Snapshot, ride: &FreeRide) -> Sheet {
    let title = ride.effort.map_or(words::RIDING, Effort::name);
    // why: the board's ride totals, less distance, which Musette cannot know.
    let mut line: Vec<Words> = ride
        .average_power
        .map(|watts| {
            vec![
                strong(words::average_power(watts)),
                plain(format!(" {}{}", words::AVERAGE, words::SEPARATOR)),
            ]
        })
        .unwrap_or_default();
    line.push(strong(words::kilojoules(ride.kilojoules)));
    Sheet {
        lead: Lead::Clock(Time::of(ride.ridden_shown_s)),
        caption: caption(title, words::FREE_RIDE),
        power: reading(Number::of(snapshot.power), words::WATTS),
        heart: heart(snapshot),
        cadence: reading(Number::of(snapshot.cadence), ""),
        tail: Tail {
            cells: Vec::new(),
            line,
        },
        finish: false,
        block: None,
    }
}

fn of_finish(finish: &Finished, plan: &Plan) -> Sheet {
    let summary = &finish.summary;
    Sheet {
        lead: Lead::Words(DONE),
        caption: caption(summary.name.to_string(), words::ridden(summary.ridden_ms)),
        power: reading(
            Number::of_average(summary.average_power),
            words::AVERAGE_WATTS,
        ),
        // why: "avg" is said once, after power; said three times it widened the bar past its live width.
        heart: reading(Number::of_average(summary.average_heart_rate), ""),
        cadence: reading(Number::of_average(summary.average_cadence), ""),
        tail: Tail {
            cells: finished(plan, summary.blocks_done),
            line: vec![
                plain(words::blocks_done(summary.blocks_done, summary.blocks)),
                strong(words::kilojoules(summary.kilojoules)),
            ],
        },
        finish: finish.celebrating,
        block: None,
    }
}

fn visible_range(profile: &spur_core::zwift_hud::Profile) -> String {
    if let Some((at, _)) = profile.position {
        let first = usize::from(at).saturating_sub(profile.current);
        let last = first.saturating_add(profile.blocks().count().saturating_sub(1));
        if first > 0 {
            return format!("Blocks {first}–{last}");
        }
    }
    "In view".to_owned()
}

fn observed_tail(interval: &spur_core::zwift_hud::Interval) -> Tail {
    let mut line = Vec::new();
    let mut cells = Vec::new();
    if let Some(profile) = interval.profile.as_ref() {
        cells = super::cells::visible(profile);
        line.push(plain(visible_range(profile)));
    }
    if let Some(seconds) = interval.workout_left_s {
        if !line.is_empty() {
            line.push(plain(words::SEPARATOR.to_owned()));
        }
        line.push(strong(spur_core::clock_text::time_left(u64::from(seconds))));
    }
    Tail { cells, line }
}

fn of_numbers(snapshot: &Snapshot, why: &NumbersOnly) -> Sheet {
    let name = match why {
        NumbersOnly::CannotFollow { name, .. } => name.to_string(),
        NumbersOnly::NoPlan | NumbersOnly::NotStarted => words::RIDING.to_owned(),
    };
    if let Some(interval) = snapshot.interval {
        let activity = match interval.instruction {
            spur_core::zwift_hud::Instruction::WarmUp => "Warmup",
            spur_core::zwift_hud::Instruction::CoolDown => "Cooldown",
            spur_core::zwift_hud::Instruction::Interval => "Interval",
        };
        let title = match (
            interval.paused,
            interval.profile.and_then(|profile| profile.position),
        ) {
            (true, _) => PAUSED.to_owned(),
            (false, Some((at, total))) => format!("Block {at} of {total}"),
            (false, None) => activity.to_owned(),
        };
        return Sheet {
            lead: Lead::Clock(Time::of(u64::from(interval.left_s))),
            caption: caption(title, name),
            power: reading(
                Number::of(snapshot.power),
                words::per_target(interval.target_watts),
            ),
            heart: heart(snapshot),
            cadence: reading(Number::of(snapshot.cadence), ""),
            tail: observed_tail(&interval),
            finish: false,
            block: None,
        };
    }
    let line = snapshot
        .erg_watts
        .map(|watts| vec![strong(words::erg(watts))])
        .unwrap_or_default();
    Sheet {
        lead: Lead::None,
        caption: caption(name, words::interval_status(why, snapshot.window_state)),
        power: reading(Number::of(snapshot.power), words::WATTS),
        heart: heart(snapshot),
        cadence: reading(Number::of(snapshot.cadence), ""),
        tail: Tail {
            cells: Vec::new(),
            line,
        },
        finish: false,
        block: None,
    }
}

impl Sheet {
    pub fn of(snapshot: &Snapshot, plan: &Plan) -> Option<Sheet> {
        match &snapshot.phase {
            Phase::Workout(view) => Some(of_workout(snapshot, view, false)),
            Phase::Paused(view) => Some(of_workout(snapshot, view, true)),
            Phase::FreeRide(ride) => Some(of_free_ride(snapshot, ride)),
            Phase::Finished(finish) => Some(of_finish(finish, plan)),
            Phase::NumbersOnly(why) => Some(of_numbers(snapshot, why)),
            Phase::WaitingForZwift | Phase::Reconnecting | Phase::Connected => None,
        }
    }
}
