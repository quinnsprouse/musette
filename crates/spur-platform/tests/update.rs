use spur_platform::update::{Refusal, exit_refusal};
#[test]
fn curl_failures() {
    for (code, status, expected) in [
        (6, 0, Refusal::Offline),
        (28, 0, Refusal::TimedOut),
        (63, 0, Refusal::TooLarge),
        (22, 503, Refusal::Unavailable),
        (22, 429, Refusal::Unavailable),
        (22, 403, Refusal::Refused),
        (60, 0, Refusal::Refused),
        (56, 404, Refusal::Refused),
        (56, 503, Refusal::Unavailable),
        (56, 200, Refusal::Interrupted),
        (18, 200, Refusal::Interrupted),
    ] {
        assert_eq!(exit_refusal(code, status), expected);
    }
}

#[test]
fn invalid_and_cancelled_requests_never_start_curl() {
    use spur_platform::update::{get, open};
    assert_eq!(get("http://example.com", &|| false), Err(Refusal::Refused));
    assert_eq!(
        get("https://example.com", &|| true),
        Err(Refusal::Interrupted)
    );
    assert_eq!(open("file:///tmp/update"), Err(Refusal::Refused));
}

const LISTING: &str = "Archive:  App.zip
Zip file size: 9824143 bytes, number of entries: 3
drwxr-xr-x  2.1 unx        0 bx stor 26-Dec-09 21:53 App.app/
-rw-r--r--  2.1 unx     1653 bX defN 26-Dec-09 21:54 App.app/Contents/Info.plist
-rwxr-xr-x  2.1 unx    90210 bX defN 26-Dec-09 21:54 App.app/Contents/MacOS/a name with spaces
3 files, 91863 bytes uncompressed, 40000 bytes compressed:  56.5%
";

// why: an archive is unpacked before its signature can be checked, so only one made of files and folders that stay in the folder it is unpacked into is unpacked at all.
#[test]
fn an_archive_is_unpacked_only_if_every_entry_stays_inside() {
    use spur_platform::update::tools::entries_stay_inside;
    assert!(entries_stay_inside(LISTING));
    let entry = "-rw-r--r--  2.1 unx     1653 bX defN 26-Dec-09 21:54 App.app/Contents/Info.plist";
    for (bad, why) in [
        (
            "lrwxr-xr-x  2.1 unx       11 bx stor 26-Dec-09 21:54 App.app/link",
            "a link",
        ),
        (
            "-rw-r--r--  2.1 unx     1653 bX defN 26-Dec-09 21:54 ../outside",
            "a path that climbs out",
        ),
        (
            "-rw-r--r--  2.1 unx     1653 bX defN 26-Dec-09 21:54 App.app/../../outside",
            "a climb further in",
        ),
        (
            "-rw-r--r--  2.1 unx     1653 bX defN 26-Dec-09 21:54 /etc/outside",
            "an absolute path",
        ),
        (
            "crw-r--r--  2.1 unx        0 bx stor 26-Dec-09 21:54 App.app/device",
            "a device",
        ),
        (
            "outside",
            "a line that is no entry, as a path with a line break leaves",
        ),
        ("-rw-r--r--  2.1 unx     1653 bX", "an entry with no path"),
    ] {
        assert!(!entries_stay_inside(&LISTING.replace(entry, bad)), "{why}");
    }
    for (cut, why) in [
        ("Archive:", "the name"),
        ("Zip file size:", "the size"),
        ("3 files", "the count"),
    ] {
        assert!(
            !entries_stay_inside(&LISTING.replace(cut, "x")),
            "without {why}"
        );
    }
    assert!(!entries_stay_inside(""));
}

// why: only a signed app bundle at a path of its own can be replaced: not a loose binary, not a copy macOS runs from a translocated folder, and not an unsigned folder named like an app.
#[test]
fn only_a_signed_app_bundle_can_be_replaced() {
    use spur_platform::update::install::{App, Stop};
    use std::path::Path;
    let unsigned = std::env::temp_dir().join(format!("spur-unsigned-{}.app", std::process::id()));
    assert!(std::fs::create_dir_all(&unsigned).is_ok());
    for path in [
        Path::new("/usr/bin/true"),
        Path::new("relative/App.app"),
        Path::new("/private/var/folders/x/AppTranslocation/y/d/App.app"),
        unsigned.as_path(),
    ] {
        assert_eq!(App::at(path).err(), Some(Stop::Unsupported), "{path:?}");
    }
    let _removed = std::fs::remove_dir_all(&unsigned);
    // why: a system app is signed, by Apple and no Developer ID team, so it has no team to match.
    assert_eq!(
        App::at(Path::new("/System/Applications/Calculator.app")).err(),
        Some(Stop::Unsupported)
    );
}
