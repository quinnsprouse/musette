use super::{BORDER_S, ICON_M, ICON_S, RADIUS_L, RADIUS_M, RADIUS_S, RADIUS_XL};

// why: the offset that centres something `inner` tall in something `outer` tall.
pub const fn centred(outer: f32, inner: f32) -> f32 {
    (outer - inner) / 2.0
}

// why: the window is Settings, as wide as its board draws it and tall enough for the longer tab; it grows only downward, and a shorter one scrolls.
pub const WINDOW: (f32, f32) = (640.0, 780.0);
pub const MIN_WINDOW: (f32, f32) = (640.0, 440.0);
pub const MAX_WINDOW: (f32, f32) = (640.0, 1200.0);
// why: the Playground's pages and stories are drawn for a wide window, which a development build's window is dragged out to.
pub const PLAYGROUND_WINDOW: (f32, f32) = (1440.0, 900.0);
pub const PLAYGROUND_MIN_WINDOW: (f32, f32) = (1280.0, 640.0);

pub const SIDEBAR: f32 = 240.0;
pub const HEADER: f32 = 52.0;
pub const NAV_ROW: f32 = 30.0;
pub const FOOTER_ROW: f32 = 32.0;
pub const GROUP_LABEL: f32 = 26.0;
pub const TITLE_PADDING_Y: f32 = 3.0;

pub const CONTROL: f32 = 28.0;
pub const NAV_CELL: f32 = 30.0;
pub const ICON_NAV: f32 = 15.0;
pub const PIN_SLOT: f32 = 24.0;
pub const ICON_PIN: f32 = 13.0;
pub const SEGMENT_HEIGHT: f32 = 24.0;
pub const SEARCH: f32 = 200.0;
pub const SEARCH_MIN: f32 = 136.0;
pub const SEARCH_ICON_TOP: f32 = centred(CONTROL, ICON_S);
pub const FIELD: f32 = 32.0;
pub const DIALOG: f32 = 360.0;
pub const MESSAGE: f32 = 480.0;
pub const NOTICE: f32 = 44.0;
pub const POPUP_BUTTON: f32 = 140.0;

pub const FORM: f32 = 560.0;
pub const FORM_ROW: f32 = 48.0;
pub const FORM_FIELD: f32 = 240.0;

pub const COLUMN_LABELS: f32 = 32.0;
pub const ROW: f32 = 40.0;
pub const ROW_TRAILING: f32 = 22.0;

pub const CARD_HEIGHT: f32 = 184.0;
pub const CARD_TOP: f32 = 64.0;

pub const AVATAR: f32 = ICON_M;
pub const DOT: f32 = 8.0;
pub const DOT_RING: f32 = 3.0;

pub const RADIUS_PANEL: f32 = RADIUS_XL;
pub const RADIUS_CARD_INNER: f32 = RADIUS_PANEL - BORDER_S;
pub const RADIUS_SEGMENT: f32 = RADIUS_L;
pub const RADIUS_CONTROL: f32 = RADIUS_M;
pub const RADIUS_CELL: f32 = RADIUS_S;
pub const RADIUS_AVATAR: f32 = AVATAR / 2.0;
pub const RADIUS_DOT: f32 = DOT / 2.0;
