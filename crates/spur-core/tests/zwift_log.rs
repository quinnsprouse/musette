#![forbid(unsafe_code)]

use spur_core::zwift_log::{CivilDate, Line, LogStart, parse_log_time, split_stamp};

fn date(year: u16, month: u8, day: u8) -> Option<CivilDate> {
    CivilDate::new(year, month, day)
}

#[test]
fn stamps_take_one_or_two_digit_hours() {
    assert_eq!(
        split_stamp("[7:05:09] hello"),
        Line::Stamped {
            seconds: 25_509,
            rest: "hello"
        }
    );
    assert_eq!(
        split_stamp("[17:05:09] x"),
        Line::Stamped {
            seconds: 61_509,
            rest: "x"
        }
    );
    assert_eq!(
        split_stamp("[0:00:00] midnight"),
        Line::Stamped {
            seconds: 0,
            rest: "midnight"
        }
    );
    assert_eq!(
        split_stamp("[23:59:59] last"),
        Line::Stamped {
            seconds: 86_399,
            rest: "last"
        }
    );
    assert_eq!(
        split_stamp("[07:05:09] padded"),
        Line::Stamped {
            seconds: 25_509,
            rest: "padded"
        }
    );
    assert_eq!(
        split_stamp("[7:05:09]"),
        Line::Stamped {
            seconds: 25_509,
            rest: ""
        }
    );
    assert_eq!(
        split_stamp("[7:05:09]tight"),
        Line::Stamped {
            seconds: 25_509,
            rest: "tight"
        }
    );
    assert_eq!(
        split_stamp("[9:00:00] [Splits] Cycling Split 2 started"),
        Line::Stamped {
            seconds: 32_400,
            rest: "[Splits] Cycling Split 2 started"
        }
    );
}

#[test]
fn lines_without_a_valid_stamp_are_continuations() {
    for line in [
        "",
        "    at frame 3",
        "[INFO] no time here",
        "[7:5:09] one-digit minute",
        "[7:05:9] one-digit second",
        "[24:00:00] no such hour",
        "[7:60:00] no such minute",
        "[7:05:60] no such second",
        "[123:00:00] three-digit hour",
        "[+7:05:09] sign",
        "[7:05:09:01] extra part",
        "[7:05] short",
        "7:05:09] no bracket",
        "[7:05:09 unclosed",
        "[٧:05:09] other digits",
    ] {
        assert_eq!(split_stamp(line), Line::Continuation(line), "{line:?}");
    }
}

#[test]
fn the_top_line_gives_date_and_start() {
    let morning = date(2027, 3, 14).map(|date| LogStart {
        date,
        seconds: 28_682,
    });
    assert!(morning.is_some());
    assert_eq!(parse_log_time("Log Time: 7:58:02 2027-03-14"), morning);
    assert_eq!(parse_log_time("Log Time: 7:58:02 2027-03-14\r"), morning);
    assert_eq!(
        parse_log_time("[7:58:02] Log Time: 7:58:02 2027-03-14"),
        morning
    );
    let evening = date(2027, 11, 2).map(|date| LogStart {
        date,
        seconds: 68_670,
    });
    assert!(evening.is_some());
    assert_eq!(parse_log_time("Log Time: 19:04:30 2027-11-02"), evening);
}

#[test]
fn a_malformed_top_line_is_not_a_start() {
    for line in [
        "Log Time: 7:58:02 2027-3-14",
        "Log Time: 7:58:02 2027-02-29",
        "Log Time: 7:58:02 2027-13-01",
        "Log Time: 7:58 2027-03-14",
        "Log Time: 25:58:02 2027-03-14",
        "Log Time: 7:58:02",
        "Log Time: 7:58:02 2027-03-14-01",
        "Log Time: 7:58:02 27-03-14",
        "Log time: 7:58:02 2027-03-14",
        "[7:58:02] [Game] previous Log Time: 7:58:02 2027-03-14",
        "",
    ] {
        assert_eq!(parse_log_time(line), None, "{line:?}");
    }
}

#[test]
fn calendar_dates_validate_months_and_leap_days() {
    assert!(CivilDate::new(2028, 2, 29).is_some());
    assert!(CivilDate::new(2000, 2, 29).is_some(), "divisible by 400");
    assert!(
        CivilDate::new(2100, 2, 29).is_none(),
        "divisible by 100 only"
    );
    assert!(CivilDate::new(2027, 2, 29).is_none());
    assert!(CivilDate::new(2027, 4, 31).is_none());
    assert!(CivilDate::new(2027, 12, 31).is_some());
    assert!(CivilDate::new(2027, 0, 1).is_none());
    assert!(CivilDate::new(2027, 13, 1).is_none());
    assert!(CivilDate::new(2027, 1, 0).is_none());
    assert!(CivilDate::new(0, 1, 1).is_none());
}

#[test]
fn days_since_epoch_match_known_dates() {
    for (year, month, day, days) in [
        (1970, 1, 1, 0),
        (1969, 12, 31, -1),
        (2000, 3, 1, 11_017),
        (2023, 12, 31, 19_722),
        (2024, 1, 1, 19_723),
        (2024, 2, 28, 19_781),
        (2024, 2, 29, 19_782),
        (2024, 3, 1, 19_783),
        (2025, 1, 1, 20_089),
    ] {
        let civil = date(year, month, day);
        assert!(civil.is_some(), "{year}-{month}-{day}");
        assert_eq!(civil.and_then(CivilDate::days_since_epoch), Some(days));
        assert_eq!(CivilDate::from_days_since_epoch(days), civil, "{days}");
    }
}

#[test]
fn days_round_trip_and_step_one_day_at_a_time() {
    let mut previous = date(1969, 12, 31);
    for days in 0..80_000 {
        let civil = CivilDate::from_days_since_epoch(days);
        assert!(
            civil.is_some() && civil > previous,
            "day {days} follows the one before"
        );
        assert_eq!(civil.and_then(CivilDate::days_since_epoch), Some(days));
        previous = civil;
    }
    assert_eq!(previous, date(2189, 1, 11));
}
