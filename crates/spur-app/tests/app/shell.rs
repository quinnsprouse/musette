use crate::screens::first_scene;
use crate::support::{rect, runtime, settle};
use spur::app::Route;
use spur::tokens::{HEADER, MIN_WINDOW, SIDEBAR, SPACE_M, SPACE_XL, WINDOW};

#[test]
fn every_screen_keeps_the_shell_regions_at_every_supported_size() {
    for scene in Route::ALL.map(first_scene) {
        for dark in [false, true] {
            for size in [WINDOW, MIN_WINDOW] {
                let mut rt = runtime(scene, dark, size);
                settle(&mut rt);
                let width = size.0 - SIDEBAR - SPACE_M;
                let height = size.1 - 2.0 * SPACE_M;
                let band = [SPACE_XL, SPACE_M, SIDEBAR - 2.0 * SPACE_XL, HEADER];
                assert_eq!(
                    rect(&rt, "panel"),
                    Some([SIDEBAR, SPACE_M, width, height]),
                    "{scene}"
                );
                assert_eq!(
                    rect(&rt, "header"),
                    Some([SIDEBAR, SPACE_M, width, HEADER]),
                    "{scene}"
                );
                assert_eq!(rect(&rt, "sidebar").map(|r| r[2]), Some(SIDEBAR), "{scene}");
                assert_eq!(rect(&rt, "title-band"), Some(band), "{scene}");
            }
        }
    }
}

#[test]
fn nothing_escapes_the_header_in_any_scene_at_the_minimum_window() {
    for (scene, _) in spur::spec().scenes {
        let mut rt = runtime(scene, false, MIN_WINDOW);
        settle(&mut rt);
        settle(&mut rt);
        let elements = rt.elements();
        let header = elements.iter().find(|e| e.key.as_deref() == Some("header"));
        assert!(header.is_some(), "{scene} has a header");
        let within = header.map_or(String::new(), |header| format!("{}/", header.path));
        let [left, top, width, height] = header.map_or([0.0; 4], |header| header.rect);
        let inside: Vec<_> = elements
            .iter()
            .filter(|element| element.path.starts_with(&within))
            .collect();
        assert!(!inside.is_empty(), "{scene}'s header holds its controls");
        for element in inside {
            let [x, y, w, h] = element.rect;
            assert!(
                x >= left - 0.5
                    && y >= top - 0.5
                    && x + w <= left + width + 0.5
                    && y + h <= top + height + 0.5,
                "{} escapes the header in {scene}: {:?}",
                element.path,
                element.rect
            );
        }
    }
}
