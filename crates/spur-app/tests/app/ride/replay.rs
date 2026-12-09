use spur::app::ride::{
    Cue, LOG_LATE_S, MAX_REPLAY_EVENTS, REPLAY_EPOCH_MS, Replay, SCRIPTS, STORIES, board_config,
    events, fixture_with, script,
};
use spur_core::ride::{
    Certainty, Event, NudgeDirection, NumbersOnly, Phase, Shown, Snapshot, WorkoutView,
};

#[test]
fn every_script_plays_in_order_and_within_its_bound() {
    for script in SCRIPTS {
        let played = events(script, REPLAY_EPOCH_MS);
        assert!(played.len() <= MAX_REPLAY_EVENTS, "{}", script.name);
        assert!(
            played.windows(2).all(|pair| match pair {
                [(a, _), (b, _)] => a <= b,
                _ => true,
            }),
            "{} plays in order",
            script.name
        );
        assert!(
            played.iter().all(|(at, event)| *at == event.at_ms()),
            "{} plays each event at its own time",
            script.name
        );
    }
}

#[test]
fn a_scripted_log_line_is_stamped_before_it_arrives() {
    let Some(demo) = script("demo") else {
        panic!("no demo script");
    };
    let start = demo.cues.iter().find_map(|(second, cue)| match cue {
        Cue::Log(_) => Some(*second),
        Cue::Zwift(_)
        | Cue::Choose
        | Cue::Press(_)
        | Cue::Steady { .. }
        | Cue::Drop(_)
        | Cue::Bar(_) => None,
    });
    let logged = events(demo, REPLAY_EPOCH_MS)
        .into_iter()
        .find_map(|(_, event)| {
            if let Event::Log {
                stamp_s,
                arrived_ms,
                ..
            } = event
            {
                Some((stamp_s, arrived_ms))
            } else {
                None
            }
        });
    let second = u64::from(start.unwrap_or_default());
    let epoch_s = REPLAY_EPOCH_MS / 1_000;
    assert_eq!(
        logged,
        Some((
            epoch_s
                .saturating_add(second)
                .saturating_sub(u64::from(LOG_LATE_S)),
            REPLAY_EPOCH_MS.saturating_add(second.saturating_mul(1_000))
        ))
    );
}

#[test]
fn a_replay_hands_over_what_is_due_and_says_when_the_next_is() {
    let Some(demo) = script("demo") else {
        panic!("no demo script");
    };
    let mut replay = Replay::new(demo, REPLAY_EPOCH_MS);
    assert_eq!(replay.next_at(), Some(REPLAY_EPOCH_MS));
    let first = replay.due(REPLAY_EPOCH_MS);
    assert!(first.len() >= 2, "Zwift, the plan and the first readings");
    assert!(replay.next_at() > Some(REPLAY_EPOCH_MS));
    assert!(replay.due(REPLAY_EPOCH_MS).is_empty(), "nothing twice");
}

fn story(name: &str) -> Option<Snapshot> {
    let story = STORIES.iter().find(|story| story.name == name);
    assert!(story.is_some(), "no story {name}");
    story.map(|story| {
        fixture_with(story.script, story.second, board_config())
            .snapshot()
            .clone()
    })
}

fn view(snapshot: &Snapshot) -> Option<&WorkoutView> {
    match &snapshot.phase {
        Phase::Workout(view) => Some(view),
        Phase::WaitingForZwift
        | Phase::Reconnecting
        | Phase::Connected
        | Phase::NumbersOnly(_)
        | Phase::Paused(_)
        | Phase::Finished(_)
        | Phase::FreeRide(_) => None,
    }
}

fn riding(snapshot: &Snapshot, holds: impl Fn(&WorkoutView) -> bool) -> bool {
    view(snapshot).is_some_and(holds)
}

fn assert_shows(name: &str, holds: impl Fn(&Snapshot) -> bool) {
    assert!(
        story(name).is_some_and(|snapshot| holds(&snapshot)),
        "{name}"
    );
}

fn quiet(s: &Snapshot) -> bool {
    !s.bar.is_open() && s.nudge.is_none()
}

// why: each story is meant to show one state; if the script drifts, the story would quietly show another.
#[test]
fn each_quiet_and_change_story_shows_the_state_it_is_named_for() {
    for name in [
        "Recovery",
        "Endurance",
        "Tempo",
        "Sweet spot",
        "Threshold",
        "VO2 max",
        "Anaerobic",
    ] {
        assert_shows(&format!("Overlay/Quiet/{name}"), |s| {
            quiet(s) && riding(s, |v| v.effort.name() == name)
        });
    }
    assert_shows("Overlay/Change/1 Recovering", |s| {
        quiet(s) && riding(s, |v| !v.inverted)
    });
    assert_shows("Overlay/Change/2 Bar opens", |s| {
        s.bar.is_open() && riding(s, |v| v.inverted && v.next.is_some())
    });
    assert_shows("Overlay/Change/3 Next block starts", |s| {
        s.bar.is_open() && riding(s, |v| v.set.is_some() && !v.inverted)
    });
    assert_shows("Overlay/Change/4 Bar folds away", quiet);
    assert_shows("Overlay/Change/5 Nudge up", |s| {
        s.nudge
            .is_some_and(|nudge| nudge.direction == NudgeDirection::Up)
    });
}

#[test]
fn each_block_and_missing_story_shows_the_state_it_is_named_for() {
    assert_shows("Overlay/Blocks/Ramp", |s| {
        quiet(s) && riding(s, |v| v.target.is_some_and(|t| t.start_watts < t.end_watts))
    });
    assert_shows("Overlay/Blocks/Ramp in the bar", |s| s.bar.is_open());
    assert_shows("Overlay/Blocks/Over 99:59", |s| {
        quiet(s) && riding(s, |v| v.block_left_shown_s > 5_999)
    });
    assert_shows("Overlay/Blocks/Over 99:59 in the bar", |s| s.bar.is_open());
    assert_shows("Overlay/Blocks/Short block", |s| {
        quiet(s) && riding(s, |v| !v.inverted)
    });
    assert_shows("Overlay/Blocks/Short block, last three seconds", |s| {
        !s.bar.is_open() && riding(s, |v| v.inverted)
    });
    assert_shows("Overlay/Missing/Cadence held", |s| {
        s.bar.is_open() && matches!(s.cadence, Shown::Held(_))
    });
    assert_shows("Overlay/Missing/Cadence gone", |s| {
        s.bar.is_open() && s.cadence == Shown::Missing
    });
    assert_shows("Overlay/Missing/Heart rate held", |s| {
        quiet(s) && matches!(s.heart_rate, Shown::Held(_))
    });
    assert_shows("Overlay/Missing/Heart rate gone", |s| {
        s.heart_rate == Shown::Missing && matches!(s.power, Shown::Fresh(_))
    });
    assert_shows("Overlay/Missing/Power held", |s| {
        matches!(s.power, Shown::Held(_))
    });
    assert_shows("Overlay/Missing/No power", |s| {
        s.power == Shown::Missing && view(s).is_some()
    });
}

#[test]
fn each_other_story_shows_the_state_it_is_named_for() {
    assert_shows("Overlay/Zwift/Paused", |s| {
        matches!(s.phase, Phase::Paused(_))
    });
    assert_shows("Overlay/Zwift/Waiting for Zwift", |s| {
        s.phase == Phase::WaitingForZwift
    });
    assert_shows("Overlay/Zwift/Reconnecting", |s| {
        s.phase == Phase::Reconnecting
    });
    assert_shows("Overlay/Zwift/Zwift connected", |s| {
        s.phase == Phase::Connected && !s.bar.is_open()
    });
    assert_shows("Overlay/Estimated/Pill", |s| {
        quiet(s) && s.certainty() == Certainty::Estimated
    });
    assert_shows("Overlay/Estimated/Bar", |s| {
        s.bar.is_open() && s.certainty() == Certainty::Estimated
    });
    assert_shows("Overlay/Finish/1 Last seconds", |s| {
        s.nudge.is_none() && riding(s, |v| v.inverted && v.next.is_none())
    });
    for name in ["2 Tally", "3 Finish bar", "4 Done"] {
        assert_shows(&format!("Overlay/Finish/{name}"), |s| {
            matches!(&s.phase, Phase::Finished(finish) if finish.celebrating == (name != "4 Done"))
                && s.bar.is_open() == (name != "4 Done")
        });
    }
    for name in ["Pill", "Bar", "After the finish"] {
        assert_shows(&format!("Overlay/Free ride/{name}"), |s| {
            matches!(s.phase, Phase::FreeRide(_)) && s.bar.is_open() == (name == "Bar")
        });
    }
    assert_shows("Overlay/Numbers only/No workout", |s| {
        s.phase == Phase::NumbersOnly(NumbersOnly::NoPlan)
    });
    assert_shows("Overlay/Numbers only/Not started", |s| {
        s.phase == Phase::NumbersOnly(NumbersOnly::NotStarted)
    });
    assert_shows("Overlay/Numbers only/Route workout", |s| {
        matches!(
            s.phase,
            Phase::NumbersOnly(NumbersOnly::CannotFollow { .. })
        )
    });
    assert_eq!(STORIES.len(), 40, "a new story gets a line here");
}
