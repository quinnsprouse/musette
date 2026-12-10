use crate::support::{rect, runtime, settle};
use spur::tokens::WINDOW;

fn centre(rect: Option<[f32; 4]>) -> f32 {
    let [x, _, width, _] = rect.unwrap_or_default();
    x + width / 2.0
}

// why: the sizes the settings board draws: a 52-point band with the tabs in the middle of the window, panels inset 28 with a one-point edge, 48-point rows and a 38 by 22 switch.
#[test]
fn settings_lays_out_its_band_tabs_and_rows_as_the_board_draws_them() {
    let mut rt = runtime("settings/zones", false, WINDOW);
    settle(&mut rt);
    assert_eq!(rect(&rt, "title-band"), Some([0.0, 0.0, WINDOW.0, 52.0]));
    let tabs = (centre(rect(&rt, "tab-0")) + centre(rect(&rt, "tab-1"))) / 2.0;
    assert!(
        (tabs - WINDOW.0 / 2.0).abs() < 4.0,
        "the tabs sit at {tabs}"
    );
    let ftp = rect(&rt, "ftp-shown").unwrap_or_default();
    assert_eq!([ftp[0], ftp[2], ftp[3]], [29.0, WINDOW.0 - 58.0, 48.0]);
    let switch = rect(&rt, "follow-zwift").unwrap_or_default();
    assert_eq!([switch[2], switch[3]], [38.0, 22.0]);
    let zone = rect(&rt, "power-zone-0").unwrap_or_default();
    assert_eq!([zone[0], zone[3]], [29.0, 38.0]);
}
