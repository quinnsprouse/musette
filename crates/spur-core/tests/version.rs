#![forbid(unsafe_code)]

use spur_core::Version;
#[test]
fn strict_and_ordered() {
    assert_eq!("v1.2.3".parse(), Ok(Version(1, 2, 3)));
    assert!(Version(1, 10, 0) > Version(1, 2, 99));
    for bad in [
        "",
        "1.2",
        "1.2.3.4",
        "1.2.3-beta",
        " 1.2.3",
        "1.+2.3",
        "V1.2.3",
        "1.2.18446744073709551616",
    ] {
        assert!(bad.parse::<Version>().is_err(), "{bad}");
    }
}
