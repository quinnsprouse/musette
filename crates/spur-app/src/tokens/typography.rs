use rune::TextStyle;

pub const FONT_FILES: &[&[u8]] = &[
    include_bytes!("../../../../assets/fonts/OpenRunde-Regular.otf"),
    include_bytes!("../../../../assets/fonts/OpenRunde-Medium.otf"),
    include_bytes!("../../../../assets/fonts/OpenRunde-Bold.otf"),
];
pub const FONT_UI: &str = "Open Runde";
pub const FONT_DATA: &str = "Open Runde";

// why: digits that keep one width, so a running clock never shifts what follows it.
pub const TABULAR: &str = "'tnum' 1";

pub const WEIGHT_REGULAR: f32 = 400.0;
pub const WEIGHT_MEDIUM: f32 = 500.0;
pub const WEIGHT_SEMIBOLD: f32 = 600.0;
pub const WEIGHT_BOLD: f32 = 700.0;

#[derive(Clone, Copy)]
pub struct Type {
    pub size: f32,
    pub line: f32,
    pub tracking: f32,
}

impl Type {
    const fn new(size: f32, line: f32) -> Self {
        Self {
            size,
            line,
            tracking: 0.0,
        }
    }

    pub fn style(self, weight: f32) -> TextStyle {
        let mut style = TextStyle::new(self.size, weight).lh(self.line);
        style.tracking = self.tracking;
        style
    }

    pub fn tabular(self, weight: f32) -> TextStyle {
        self.style(weight).features(TABULAR)
    }
}

impl Type {
    const fn tracked(self, tracking: f32) -> Self {
        Self { tracking, ..self }
    }
}

// why: the overlay is read at a glance across a room, so its type sits outside the window's scale; these steps are used only by the pill and the bar.
pub const TEXT_PILL: Type = Type::new(20.0, 24.0);
pub const TEXT_PILL_UNIT: Type = Type::new(13.0, 16.0);
pub const TEXT_CHIP: Type = Type::new(14.0, 16.0);
pub const TEXT_BAR_CLOCK: Type = Type::new(48.0, 54.0).tracked(-1.0);
pub const TEXT_BAR_NUMBER: Type = Type::new(34.0, 40.0).tracked(-0.4);
// why: the bar's three readings, two points under the number step so their digits stand as tall as the boards' and the widest bar still fits the boards' width.
pub const TEXT_BAR_READING: Type = Type::new(32.0, 38.0).tracked(-0.4);
pub const TEXT_BAR_UNIT: Type = Type::new(17.0, 20.0);
// why: the "h" and "m" of "1h 59m" beside the large countdown, about 60% of its digits, as the boards' "1h 42m" sets them.
pub const TEXT_BAR_CLOCK_UNIT: Type = Type::new(28.0, 34.0);
pub const TEXT_BAR_CAPTION: Type = Type::new(15.0, 18.0);
// why: the line under the profile, set smaller than the caption so time left and the end time fit the chart's width.
pub const TEXT_BAR_TAIL: Type = Type::new(13.0, 16.0);
// why: the line under a pill the pointer rests on, and the keys of the shortcut it names: read from the desk with the pointer there, so they are the window's size, not the room's.
pub const TEXT_HINT: Type = Type::new(13.0, 16.0);
pub const TEXT_KEYCAP: Type = Type::new(11.0, 16.0);

// why: Settings follows its own board, set a step larger than the kit's window scale, so these steps are used only there; its rows are `TEXT_XL` and its keycaps `TEXT_M`.
pub const TEXT_SETTINGS_TITLE: Type = Type::new(17.0, 24.0);
pub const TEXT_SETTINGS_VALUE: Type = Type::new(18.0, 24.0);
pub const TEXT_SETTINGS_FIELD: Type = Type::new(16.0, 22.0);
pub const TEXT_SETTINGS_NOTE: Type = Type::new(14.0, 20.0);

scale!(TYPE_SCALE: Type {
    TEXT_XXS = Type::new(9.0, 10.0),
    TEXT_XS = Type::new(11.0, 14.0),
    TEXT_S = Type::new(12.0, 16.0),
    TEXT_M = Type::new(13.0, 16.0),
    TEXT_CELL = Type::new(13.0, 18.0),
    TEXT_L = Type::new(14.0, 18.0),
    TEXT_XL = Type::new(15.0, 20.0),
    TEXT_XXL = Type::new(22.0, 26.0),
    TEXT_3XL = Type::new(28.0, 34.0),
    TEXT_4XL = Type::new(36.0, 40.0),
});
