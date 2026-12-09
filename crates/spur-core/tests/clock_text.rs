#![forbid(unsafe_code)]

use spur_core::clock_text::{
    ClockParts, MISSING, Rounding, clock, clock_of_day, clock_of_day_short, clock_parts, time_left,
    watts, whole_seconds,
};

#[test]
fn minutes_and_seconds_carry_no_leading_zero_on_minutes() {
    assert_eq!(clock(0), "0:00");
    assert_eq!(clock(8), "0:08");
    assert_eq!(clock(59), "0:59");
    assert_eq!(clock(60), "1:00");
    assert_eq!(clock(237), "3:57");
    assert_eq!(clock(42 * 60 + 10), "42:10");
    assert_eq!(clock(99 * 60 + 59), "99:59");
}

#[test]
fn from_one_hundred_minutes_the_clock_reads_hours_and_minutes() {
    assert_eq!(
        clock_parts(99 * 60 + 59),
        ClockParts::MinutesSeconds {
            minutes: 99,
            seconds: 59
        }
    );
    assert_eq!(
        clock_parts(100 * 60),
        ClockParts::HoursMinutes {
            hours: 1,
            minutes: 40
        }
    );
    assert_eq!(clock(100 * 60), "1h 40m");
    assert_eq!(clock(102 * 60 + 59), "1h 42m");
    assert_eq!(clock(3 * 3600), "3h 0m");
    assert_eq!(
        clock_parts(u64::MAX),
        ClockParts::HoursMinutes {
            hours: u64::MAX / 3600,
            minutes: 0
        }
    );
}

#[test]
fn a_countdown_returns_to_minutes_once_they_fit() {
    let shown: Vec<String> = [6001, 6000, 5999, 5940].into_iter().map(clock).collect();
    assert_eq!(shown, ["1h 40m", "1h 40m", "99:59", "99:00"]);
}

#[test]
fn rounding_is_chosen_by_the_caller() {
    for (millis, up, down) in [
        (0, 0, 0),
        (3000, 3, 3),
        (3001, 4, 3),
        (3999, 4, 3),
        (4000, 4, 4),
        (999, 1, 0),
        (u64::MAX, u64::MAX / 1000 + 1, u64::MAX / 1000),
    ] {
        assert_eq!(whole_seconds(millis, Rounding::Up), up, "{millis} up");
        assert_eq!(whole_seconds(millis, Rounding::Down), down, "{millis} down");
    }
    assert_eq!(Rounding::default(), Rounding::Down);
}

#[test]
fn time_left_reads_as_words() {
    assert_eq!(time_left(23 * 60 + 57), "23:57 left");
    assert_eq!(time_left(0), "0:00 left");
    assert_eq!(time_left(6000), "1h 40m left");
}

#[test]
fn clock_of_day_is_twelve_hour_lower_case() {
    for (minutes, shown) in [
        (0, "12:00 am"),
        (1, "12:01 am"),
        (59, "12:59 am"),
        (60, "1:00 am"),
        (719, "11:59 am"),
        (720, "12:00 pm"),
        (721, "12:01 pm"),
        (780, "1:00 pm"),
        (19 * 60 + 42, "7:42 pm"),
        (1439, "11:59 pm"),
        (1440, "12:00 am"),
        (1440 + 10, "12:10 am"),
        (u16::MAX, "12:15 pm"),
    ] {
        assert_eq!(clock_of_day(minutes), shown, "{minutes}");
    }
}

#[test]
fn watts_show_a_dash_when_missing() {
    assert_eq!(watts(Some(0)), "0");
    assert_eq!(watts(Some(245)), "245");
    assert_eq!(watts(Some(-12)), "-12");
    assert_eq!(watts(None), MISSING);
    assert!(!MISSING.is_empty());
}

#[test]
fn the_short_clock_of_day_is_the_same_time_without_am_or_pm() {
    for (minutes, shown) in [
        (0, "12:00"),
        (60, "1:00"),
        (721, "12:01"),
        (19 * 60 + 42, "7:42"),
        (1439, "11:59"),
        (1440, "12:00"),
    ] {
        assert_eq!(clock_of_day_short(minutes), shown);
    }
}
