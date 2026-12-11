use super::{
    super::{
        buttons::{
            button, danger_button, history, icon_button, primary_button, secondary_button,
            toolbar_action, toolbar_button,
        },
        controls::{
            NavKind, label, nav_row, search_field, segment, segmented, status_dot, tab,
            text_segment,
        },
        form::popup_button,
        icons,
        notice::notice,
        press::{Edit, Press},
        table::{SortMark, column_header},
    },
    idle, metrics, sorted,
};
use crate::tokens::{self, Palette};
use rune::{El, TextEdit, col, icon, row};

fn icon_segments<S: 'static>(p: Palette) -> El {
    segmented(
        [
            segment("gallery-list", "List", &icons::LIST, true, idle::<S>(), p),
            segment("gallery-grid", "Grid", &icons::GRID, false, idle::<S>(), p),
        ],
        p,
    )
}

fn word_segments<S: 'static>(p: Palette) -> El {
    segmented(
        [
            text_segment("gallery-word-on", "Center", true, idle::<S>(), p),
            text_segment("gallery-word", "Right", false, idle::<S>(), p),
        ],
        p,
    )
}

fn buttons<S: 'static>(p: Palette) -> El {
    let glyph = |glyph| icon(glyph, tokens::ICON_M);
    row()
        .w_full()
        .flex_wrap()
        .gaps(tokens::SPACE_M, tokens::SPACE_M)
        .items_center()
        .children([
            tab("gallery-tab-on", "Selected", Some(12), true, idle::<S>(), p),
            tab("gallery-tab", "Tab", Some(4), false, idle::<S>(), p),
            icon_segments::<S>(p),
            word_segments::<S>(p),
            toolbar_button(
                "gallery-filter",
                "Toolbar",
                glyph(&icons::FILTER),
                Some("Toolbar"),
                idle::<S>(),
                p,
            ),
            toolbar_action(
                "gallery-off",
                "Disabled",
                glyph(&icons::PLUS),
                Some("Disabled"),
                Press::OFF,
                p,
            ),
            primary_button("gallery-primary", "Primary", idle::<S>(), p),
            primary_button("gallery-primary-off", "Disabled", Press::OFF, p),
            secondary_button("gallery-secondary", "Secondary", idle::<S>(), p),
            danger_button("gallery-danger", "Delete", idle::<S>(), p),
            button("gallery-plain", "Plain", true, p)
                .px(tokens::SPACE_M)
                .child(label(
                    "Plain",
                    tokens::TEXT_M,
                    tokens::WEIGHT_MEDIUM,
                    p.text,
                )),
            icon_button("gallery-icon", "Add", &icons::PLUS, idle::<S>(), p),
            icon_button(
                "gallery-icon-off",
                "Unavailable",
                &icons::SETTINGS,
                Press::OFF,
                p,
            ),
            history(idle::<S>(), Press::OFF, p),
        ])
}

fn fields_and_navigation<S: 'static>(p: Palette) -> El {
    row()
        .w_full()
        .flex_wrap()
        .gaps(tokens::SPACE_M, tokens::SPACE_XL)
        .items_center()
        .children([
            search_field(
                "gallery-search",
                &TextEdit::new(""),
                "Search field",
                Edit::drawn(),
                p,
            ),
            popup_button("gallery-popup", "Popup button", "Popup", idle::<S>(), p),
            nav_row(
                "gallery-nav-on",
                "Selected",
                icon(&icons::PLACE, tokens::ICON_M).color(p.text),
                Some("12".into()),
                NavKind::Tab {
                    selected: true,
                    press: idle::<S>(),
                },
                p,
            )
            .w(metrics::NAV_SAMPLE),
            nav_row(
                "gallery-nav",
                "Navigation row",
                status_dot(p.success, p),
                None,
                NavKind::Action(idle::<S>()),
                p,
            )
            .w(metrics::NAV_SAMPLE),
            column_header(
                "gallery-sort",
                "Sorted",
                sorted::<S>(SortMark::Ascending),
                p,
            ),
            column_header(
                "gallery-sortable",
                "Sortable",
                sorted::<S>(SortMark::Sortable),
                p,
            ),
        ])
}

pub(super) fn controls<S: 'static>(p: Palette) -> El {
    col()
        .gap(tokens::SPACE_M)
        .children([buttons::<S>(p), fields_and_navigation::<S>(p)])
}

pub(super) fn notices<S: 'static>(p: Palette) -> El {
    notice(
        "gallery-notice",
        "Couldn't save “Hill Repeats”: permission denied.",
        [
            secondary_button("gallery-retry", "Try again", idle::<S>(), p),
            secondary_button("gallery-dismiss", "Dismiss", idle::<S>(), p),
        ],
        p,
    )
}
