use super::{
    super::{
        buttons::primary_button,
        controls::{NavKind, avatar, nav_row, tablist},
        icons,
        shell::{
            empty_state, group_label, header, header_title, raised, sidebar_column, sidebar_title,
            sidebar_toggle,
        },
    },
    idle, metrics,
};
use crate::tokens::{self, Palette};
use rune::{El, col, icon, row};

fn places<S: 'static>(p: Palette) -> El {
    let toggle = sidebar_toggle("Hide sidebar", idle::<S>(), p);
    col()
        .w(tokens::SIDEBAR)
        .h(metrics::FRAME)
        .pt(tokens::SPACE_XL)
        .fill(p.background)
        .radius(tokens::RADIUS_PANEL)
        .child(sidebar_column([
            sidebar_title(crate::TITLE, Some(toggle), p),
            col().children([
                group_label("Folders", p),
                tablist(
                    col(),
                    [
                        nav_row(
                            "gallery-place-all",
                            "All workouts",
                            icon(&icons::PLACE, tokens::ICON_M).color(p.text),
                            Some("24".into()),
                            NavKind::Tab {
                                selected: true,
                                press: idle::<S>(),
                            },
                            p,
                        ),
                        nav_row(
                            "gallery-place-archive",
                            "Downloaded",
                            icon(&icons::ARCHIVE, tokens::ICON_M).color(p.icon),
                            None,
                            NavKind::Tab {
                                selected: false,
                                press: idle::<S>(),
                            },
                            p,
                        ),
                    ],
                ),
            ]),
            col().children([
                group_label("Pinned", p),
                nav_row(
                    "gallery-pinned",
                    "Hill Repeats",
                    avatar('H', p),
                    None,
                    NavKind::Action(idle::<S>()),
                    p,
                ),
            ]),
        ]))
}

fn panel<S: 'static>(p: Palette) -> El {
    let create = primary_button("gallery-empty-create", "Open folder", idle::<S>(), p);
    raised(col(), p)
        .w(metrics::PANEL)
        .h(metrics::FRAME)
        .children([
            header([header_title("Workouts", p)], [], p),
            empty_state(
                "No workouts yet",
                Some("Save a workout in Zwift and it appears here."),
                [create],
                p,
            ),
        ])
}

pub(super) fn frame<S: 'static>(p: Palette) -> El {
    row()
        .gap(tokens::SPACE_XL)
        .items_start()
        .children([places::<S>(p), panel::<S>(p)])
}
