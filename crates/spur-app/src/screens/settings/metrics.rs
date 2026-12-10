// why: the sizes of the settings board, each as it is drawn there.
pub const BAND: f32 = 52.0;
pub const LIGHTS_LEFT: f32 = 18.0;
pub const BAND_SIDE: f32 = 14.0;

pub const TABS_PAD: f32 = 3.0;
pub const TABS_RADIUS: f32 = 10.0;
pub const TAB_PAD: (f32, f32) = (18.0, 4.0);
pub const TAB_RADIUS: f32 = 7.0;

pub const BODY_TOP: f32 = 24.0;
pub const BODY_SIDE: f32 = 28.0;
pub const BODY_GAP: f32 = 26.0;
pub const SECTION_GAP: f32 = 10.0;
// why: the note is set smaller than its title, so it is raised this much to stand on the title's baseline.
pub const NOTE_LIFT: f32 = 1.0;

pub const PANEL_RADIUS: f32 = 12.0;
pub const PANEL_PAD: f32 = 14.0;
// why: a row that ends in a control stands closer to the panel's edge than one that ends in words.
pub const PANEL_PAD_CONTROL: f32 = 10.0;
pub const ROW_GAP: f32 = 12.0;
pub const ROW: f32 = 48.0;
pub const ZONE_ROW: f32 = 38.0;
pub const FLOOR_ROW: f32 = 44.0;
pub const HABIT_ROW: f32 = 58.0;
pub const SHORTCUT_ROW: f32 = 46.0;

pub const ZONE_ICON: f32 = 20.0;
pub const COLUMN_PERCENT: f32 = 120.0;
pub const COLUMN_WATTS: f32 = 130.0;
pub const VALUE_GAP: f32 = 4.0;

pub const SWITCH: (f32, f32) = (38.0, 22.0);
pub const SWITCH_PAD: f32 = 2.0;
pub const KNOB: f32 = 18.0;
pub const KNOB_ON: f32 = SWITCH.0 - SWITCH_PAD - KNOB;
pub const SWITCH_RADIUS: f32 = SWITCH.1 / 2.0;
pub const KNOB_RADIUS: f32 = KNOB / 2.0;

pub const SEGMENTS_PAD: f32 = 3.0;
pub const SEGMENTS_RADIUS: f32 = 9.0;
pub const SEGMENT_PAD: (f32, f32) = (12.0, 3.0);
pub const SEGMENT_RADIUS: f32 = 6.0;

pub const FIELD_HEIGHT: f32 = 30.0;
pub const FIELD_RADIUS: f32 = 8.0;
pub const FIELD_PAD: f32 = 10.0;
// why: a field is as wide as its widest number and its unit: three digits and "bpm", or four and "W".
pub const FIELD_BPM: f32 = 84.0;
pub const FIELD_WATTS: f32 = 82.0;
pub const UNIT_BPM: f32 = 28.0;
pub const UNIT_WATTS: f32 = 15.0;
pub const UNIT_TOP: f32 = 5.0;

pub const SCALE_PAD_TOP: f32 = 16.0;
pub const SCALE_GAP: f32 = 4.0;
pub const SCALE_BAR: f32 = 8.0;
pub const SCALE_RADIUS: f32 = 4.0;
pub const SCALE_TEXT_GAP: f32 = 8.0;
pub const SWATCH: f32 = 44.0;

pub const STATUS_PAD: f32 = 12.0;
pub const STATUS_MARK: f32 = 20.0;
pub const STATUS_MARK_RADIUS: f32 = STATUS_MARK / 2.0;

pub const CARD_GAP: f32 = 10.0;
pub const CARD_PAD: (f32, f32) = (14.0, 12.0);
// why: the board draws three spots and the pill has five, so each card's small screen is three quarters of the board's, which stands five in the one row.
pub const SMALL_SCREEN: (f32, f32) = (84.0, 48.0);
pub const SMALL_SCREEN_PAD: (f32, f32) = (6.0, 5.0);
pub const SMALL_SCREEN_RADIUS: f32 = 6.0;
pub const SMALL_PILL: (f32, f32) = (22.0, 7.0);
pub const SMALL_PILL_RADIUS: f32 = 3.5;

pub const KEYCAP: (f32, f32) = (26.0, 24.0);
pub const KEYCAP_RADIUS: f32 = 6.0;
pub const KEYCAP_GAP: f32 = 4.0;

pub const CHIP_HEIGHT: f32 = 28.0;
pub const NOTES_HEIGHT: f32 = 120.0;
pub const NOTES_GAP: f32 = 6.0;
pub const CHIP_PAD: f32 = 12.0;
pub const CHIP_RADIUS: f32 = CHIP_HEIGHT / 2.0;
