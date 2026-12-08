#![forbid(unsafe_code)]

use spur_core::zwift_log::{CivilDate, LogClock, LogLine, LogStart, parse_log_time};

const DAY: i64 = 86_400;

fn at(days: i64, hour: i64, minute: i64, second: i64) -> Option<i64> {
    days.checked_mul(DAY)?
        .checked_add(hour.checked_mul(3600)?)?
        .checked_add(minute.checked_mul(60)?)?
        .checked_add(second)
}

fn started(top: &str) -> LogClock {
    let mut clock = LogClock::new(0);
    let start = parse_log_time(top);
    assert!(start.is_some(), "{top:?} is a top line");
    if let Some(start) = start {
        assert!(clock.start(start).is_some());
    }
    clock
}

fn date(year: u16, month: u8, day: u8) -> Option<CivilDate> {
    CivilDate::new(year, month, day)
}

#[test]
fn a_clock_without_a_top_line_places_nothing() {
    let mut clock = LogClock::new(0);
    assert_eq!(clock.place(3600), None);
    assert_eq!(clock.date(), None);
    assert_eq!(
        clock.read("[1:00:00] early"),
        LogLine::Stamped {
            seconds: 3600,
            at: None,
            rest: "early"
        }
    );
}

#[test]
fn midnight_rolls_into_the_next_month_and_year() {
    for (top, before, after, next) in [
        (
            "Log Time: 23:59:50 2027-02-28",
            20_877,
            20_878,
            date(2027, 3, 1),
        ),
        (
            "Log Time: 23:59:50 2028-02-28",
            21_242,
            21_243,
            date(2028, 2, 29),
        ),
        (
            "Log Time: 23:59:50 2026-12-31",
            20_818,
            20_819,
            date(2027, 1, 1),
        ),
    ] {
        let mut clock = started(top);
        assert_eq!(clock.place(86_399), at(before, 23, 59, 59), "{top}");
        assert_eq!(clock.place(5), at(after, 0, 0, 5), "{top}");
        assert_eq!(clock.date(), next, "{top}");
        assert_eq!(
            clock.place(3 * 3600),
            at(after, 3, 0, 0),
            "{top} stays on the new day"
        );
    }
}

#[test]
fn a_leap_day_rolls_into_march() {
    let mut clock = started("Log Time: 23:00:00 2028-02-29");
    assert_eq!(clock.place(30), at(21_244, 0, 0, 30));
    assert_eq!(clock.date(), date(2028, 3, 1));
}

#[test]
fn a_small_step_back_stays_on_the_same_day() {
    let mut clock = started("Log Time: 20:00:00 2027-03-14");
    assert_eq!(clock.place(72_010), at(20_891, 20, 0, 10));
    assert_eq!(clock.place(72_008), at(20_891, 20, 0, 8));
    assert_eq!(clock.place(72_011), at(20_891, 20, 0, 11));
}

#[test]
fn a_late_line_from_before_midnight_keeps_its_own_day() {
    let mut clock = started("Log Time: 23:59:58 2027-03-14");
    assert_eq!(clock.place(2), at(20_892, 0, 0, 2));
    assert_eq!(clock.place(86_399), at(20_891, 23, 59, 59));
    assert_eq!(clock.place(3), at(20_892, 0, 0, 3));
}

#[test]
fn the_offset_moves_every_time_by_the_same_amount() {
    let mut clock = LogClock::new(3600);
    let start = parse_log_time("Log Time: 7:00:00 2027-03-14");
    assert_eq!(
        start.and_then(|start| clock.start(start)),
        at(20_891, 6, 0, 0)
    );
    assert_eq!(clock.place(7 * 3600 + 1), at(20_891, 6, 0, 1));
}

#[test]
fn a_made_up_log_from_before_ten_reads_in_order() {
    let mut clock = LogClock::new(0);
    let log = [
        "Log Time: 7:58:02 2027-03-14",
        "[7:58:02] [OS] made-up system line",
        "   a stray continuation",
        "[9:59:59] last one-digit hour",
        "[10:00:00] first two-digit hour",
        "%%% not a stamp %%%",
    ];
    let read: Vec<LogLine<'_>> = log.iter().map(|line| clock.read(line)).collect();
    assert_eq!(
        read[0],
        LogLine::Start {
            start: LogStart {
                date: CivilDate::new(2027, 3, 14).unwrap_or_else(|| panic!("a date")),
                seconds: 28_682
            },
            at: at(20_891, 7, 58, 2),
        }
    );
    assert_eq!(
        read[1],
        LogLine::Stamped {
            seconds: 28_682,
            at: at(20_891, 7, 58, 2),
            rest: "[OS] made-up system line"
        }
    );
    assert_eq!(read[2], LogLine::Continuation("   a stray continuation"));
    assert_eq!(
        read[3],
        LogLine::Stamped {
            seconds: 35_999,
            at: at(20_891, 9, 59, 59),
            rest: "last one-digit hour"
        }
    );
    assert_eq!(
        read[4],
        LogLine::Stamped {
            seconds: 36_000,
            at: at(20_891, 10, 0, 0),
            rest: "first two-digit hour"
        }
    );
    assert_eq!(read[5], LogLine::Continuation("%%% not a stamp %%%"));
}

#[test]
fn a_second_top_line_starts_the_clock_afresh() {
    let mut clock = LogClock::new(0);
    let lines = [
        "Log Time: 7:58:02 2027-03-14",
        "[8:00:00] morning ride",
        "Log Time: 23:59:40 2027-12-31",
        "[23:59:59] before the new year",
        "[0:00:00] after it",
        "[0:00:01] still after",
    ];
    let times: Vec<Option<i64>> = lines
        .iter()
        .map(|line| match clock.read(line) {
            LogLine::Start { at, .. } | LogLine::Stamped { at, .. } => at,
            LogLine::Continuation(_) => None,
        })
        .collect();
    assert_eq!(
        times,
        [
            at(20_891, 7, 58, 2),
            at(20_891, 8, 0, 0),
            at(21_183, 23, 59, 40),
            at(21_183, 23, 59, 59),
            at(21_184, 0, 0, 0),
            at(21_184, 0, 0, 1),
        ]
    );
    assert_eq!(clock.date(), date(2028, 1, 1));
}
