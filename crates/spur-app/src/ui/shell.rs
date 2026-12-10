use super::{buttons::icon_button, controls::label, icons, press::Press};
use crate::tokens::{self, Palette};
use rune::{Align, Chrome, Color, Cx, El, Shadow, col, el, row};

const PANEL: &str = "panel";
const SHELL_INSET: f32 = tokens::SPACE_M;
const SIDEBAR_INSET: f32 = tokens::SPACE_XL;
const BAND_INSET: f32 = tokens::SPACE_M;
const BAND_GAP: f32 = tokens::SPACE_XL;
const HEADER_INSET: f32 = tokens::SPACE_XL;
// why: the native lights keep AppKit's size and pitch, so the title band leaves them exactly their span, starting where it starts, centred in its height.
const LIGHTS_SLOT: f32 = Chrome::TRAFFIC_PITCH + Chrome::TRAFFIC_PITCH + Chrome::TRAFFIC_LIGHT;
pub const TRAFFIC_LIGHTS: (f32, f32) = (
    SIDEBAR_INSET + BAND_INSET,
    SHELL_INSET + tokens::centred(tokens::HEADER, Chrome::TRAFFIC_LIGHT),
);
// why: with the sidebar hidden its toggle floats where the title band held it, so the header starts past that toggle by its usual inset.
const HIDDEN_HEADER_INSET: f32 =
    SIDEBAR_INSET + BAND_INSET + LIGHTS_SLOT + BAND_GAP + tokens::CONTROL + HEADER_INSET
        - SHELL_INSET;

pub(super) fn elevated(control: El, stack: impl IntoIterator<Item = Shadow>) -> El {
    stack.into_iter().fold(control, El::box_shadow)
}

pub(super) fn raised(surface: El, p: Palette) -> El {
    let surface = surface
        .radius(tokens::RADIUS_PANEL)
        .clip_rounded(tokens::RADIUS_PANEL)
        .fill(p.panel);
    elevated(surface, p.elevation_panel())
}

pub(super) fn framed(surface: El, edge: Color) -> El {
    surface
        .radius(tokens::RADIUS_PANEL)
        .border(tokens::BORDER_S, edge)
        .padding(tokens::BORDER_S)
}

enum Side {
    Shown(El),
    Hidden(El),
}

// why: only ui builds a sidebar, so a hidden one's toggle is always ui's own, as wide as the header's inset counts on.
pub struct Sidebar(Side);

impl Sidebar {
    pub fn hidden(name: impl Into<String>, press: Press, p: Palette) -> Sidebar {
        Sidebar(Side::Hidden(sidebar_toggle(name, press, p)))
    }
}

fn panel(header: El, content: El, p: Palette) -> El {
    raised(col().key(PANEL), p)
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .h_full()
        .motion(tokens::MOTION_LARGE)
        .children([header, content])
}

pub fn shell(sidebar: Sidebar, header: El, content: El, p: Palette) -> El {
    let (children, inset) = match sidebar.0 {
        Side::Shown(sidebar) => ([sidebar, panel(header, content, p)], 0.0),
        Side::Hidden(toggle) => (
            [
                panel(header.pl(HIDDEN_HEADER_INSET), content, p),
                band([toggle]).absolute(SIDEBAR_INSET, SHELL_INSET),
            ],
            SHELL_INSET,
        ),
    };
    row()
        .key("shell")
        .w_full()
        .h_full()
        .py(SHELL_INSET)
        .pr(SHELL_INSET)
        .pl(inset)
        .fill(p.background)
        .children(children)
}

pub fn panel_width<S>(cx: &Cx<S>) -> Option<f32> {
    cx.layout_size(PANEL).map(|[width, _]| width)
}

pub fn header_room<S>(cx: &Cx<S>, sidebar: &Sidebar) -> Option<f32> {
    let leading = match sidebar.0 {
        Side::Shown(_) => HEADER_INSET,
        Side::Hidden(_) => HIDDEN_HEADER_INSET,
    };
    panel_width(cx).map(|width| width - leading - HEADER_INSET)
}

pub fn sidebar_toggle(name: impl Into<String>, press: Press, p: Palette) -> El {
    icon_button("sidebar-toggle", name, &icons::SIDEBAR, press, p)
}

pub fn sidebar(children: impl IntoIterator<Item = El>) -> Sidebar {
    Sidebar(Side::Shown(sidebar_column(children)))
}

pub(super) fn sidebar_column(children: impl IntoIterator<Item = El>) -> El {
    col()
        .key("sidebar")
        .w(tokens::SIDEBAR)
        .h_full()
        .px(SIDEBAR_INSET)
        .pb(tokens::SPACE_XS)
        .gap(tokens::SPACE_3XL)
        .children(children)
}

fn band(controls: impl IntoIterator<Item = El>) -> El {
    row()
        .h(tokens::HEADER)
        .pl(BAND_INSET)
        .gap(BAND_GAP)
        .items_center()
        .child(el().w(LIGHTS_SLOT))
        .children(controls)
}

// why: the band beside the traffic lights takes the one control a sidebar puts there, a toggle or a back button, or none on a window with nowhere else to go.
pub fn title_band(controls: impl IntoIterator<Item = El>) -> El {
    band(controls).key("title-band").window_drag()
}

pub fn sidebar_title(name: &str, trailing: Option<El>, p: Palette) -> El {
    row()
        .h(tokens::FOOTER_ROW)
        .mt(-tokens::SPACE_S)
        .items_center()
        .justify_between()
        .child(label(name, tokens::TEXT_XXL, tokens::WEIGHT_BOLD, p.text).px(tokens::SPACE_S))
        .children(trailing)
}

pub fn group_label(name: &str, p: Palette) -> El {
    row()
        .h(tokens::GROUP_LABEL)
        .px(tokens::SPACE_M)
        .items_center()
        .child(label(
            name,
            tokens::TEXT_S,
            tokens::WEIGHT_MEDIUM,
            p.tertiary,
        ))
}

pub fn header(
    leading: impl IntoIterator<Item = El>,
    trailing: impl IntoIterator<Item = El>,
    p: Palette,
) -> El {
    let drag = el().grow(1.0).min_w(0.0).h(tokens::HEADER).window_drag();
    row()
        .key("header")
        .w_full()
        .h(tokens::HEADER)
        .pl(HEADER_INSET)
        .pr(HEADER_INSET)
        .gap(tokens::SPACE_3XL)
        .items_center()
        .box_shadow(p.hairline(p.line))
        .children(leading)
        .child(drag)
        .children(trailing)
}

pub fn header_title(name: &str, p: Palette) -> El {
    label(name, tokens::TEXT_XL, tokens::WEIGHT_BOLD, p.text)
        .px(tokens::SPACE_S)
        .py(tokens::TITLE_PADDING_Y)
}

pub fn empty_state(
    title: &str,
    detail: Option<&str>,
    actions: impl IntoIterator<Item = El>,
    p: Palette,
) -> El {
    let text = col()
        .center()
        .gap(tokens::SPACE_S)
        .child(label(title, tokens::TEXT_XL, tokens::WEIGHT_MEDIUM, p.text))
        .children(detail.map(|detail| {
            label(detail, tokens::TEXT_M, tokens::WEIGHT_REGULAR, p.secondary)
                .max_w(tokens::MESSAGE)
                .wrap()
                .align(Align::Center)
        }));
    let actions: Vec<El> = actions.into_iter().collect();
    let state = col()
        .key("empty-state")
        .grow(1.0)
        .w_full()
        .center()
        .gap(tokens::SPACE_XL)
        .child(text);
    if actions.is_empty() {
        state
    } else {
        state.child(row().gap(tokens::SPACE_M).children(actions))
    }
}
