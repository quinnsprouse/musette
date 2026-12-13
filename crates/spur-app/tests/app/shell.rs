use crate::support::{rect, runtime, settle};
use spur::tokens::{MAX_WINDOW, MIN_WINDOW, WINDOW};

const BAND: f32 = 52.0;

// why: the band keeps its height and the page takes the rest, from the shortest window to the tallest.
#[test]
fn every_scene_keeps_the_band_and_the_page_at_every_supported_size() {
    for (scene, _) in spur::spec().scenes {
        for size in [WINDOW, MIN_WINDOW, MAX_WINDOW] {
            let mut rt = runtime(scene, false, size);
            settle(&mut rt);
            // why: a generated screen has the starter's sidebar and inset panel. Only Settings puts its tabs across the full window.
            if rt.state.route != spur::app::Route::Settings {
                assert_eq!(
                    rect(&rt, "shell"),
                    Some([0.0, 0.0, size.0, size.1]),
                    "{scene}"
                );
                assert!(
                    rect(&rt, "title-band")
                        .is_some_and(|[_, _, _, height]| (height - BAND).abs() < 0.5),
                    "{scene}"
                );
                assert!(
                    rect(&rt, "panel")
                        .is_some_and(|[_, y, _, h]| y > 0.0 && (h + 2.0 * y - size.1).abs() < 0.5),
                    "{scene}"
                );
                continue;
            }
            assert_eq!(
                rect(&rt, "title-band"),
                Some([0.0, 0.0, size.0, BAND]),
                "{scene}"
            );
            let page = rect(&rt, "zones").or_else(|| rect(&rt, "overlay"));
            assert_eq!(page, Some([0.0, BAND, size.0, size.1 - BAND]), "{scene}");
        }
    }
}

#[test]
fn nothing_escapes_the_band_in_any_scene_at_the_minimum_window() {
    for (scene, _) in spur::spec().scenes {
        let mut rt = runtime(scene, false, MIN_WINDOW);
        settle(&mut rt);
        settle(&mut rt);
        let elements = rt.elements();
        let band = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("title-band"));
        assert!(band.is_some(), "{scene} has a band");
        let within = band.map_or(String::new(), |band| format!("{}/", band.path));
        let [left, top, width, height] = band.map_or([0.0; 4], |band| band.rect);
        let inside: Vec<_> = elements
            .iter()
            .filter(|element| element.path.starts_with(&within))
            .collect();
        assert!(!inside.is_empty(), "{scene}'s band holds its tabs");
        for element in inside {
            let [x, y, w, h] = element.rect;
            assert!(
                x >= left - 0.5
                    && y >= top - 0.5
                    && x + w <= left + width + 0.5
                    && y + h <= top + height + 0.5,
                "{} escapes the band in {scene}: {:?}",
                element.path,
                element.rect
            );
        }
    }
}
