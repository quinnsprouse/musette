use crate::support::{rect, runtime, settle};
use spur::tokens::WINDOW;

#[test]
fn settings_shares_the_shell_and_lines_up_its_rows() {
    let mut rt = runtime("settings/general", false, WINDOW);
    settle(&mut rt);
    assert_eq!(rect(&rt, "settings-back"), Some([92.0, 20.0, 28.0, 28.0]));
    assert_eq!(rect(&rt, "section-0"), Some([12.0, 126.0, 216.0, 30.0]));
    let appearance = rect(&rt, "appearance").unwrap_or_default();
    assert_eq!([appearance[2], appearance[3]], [140.0, 28.0]);
}
