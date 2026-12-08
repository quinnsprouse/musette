use rune::Spring;

scale!(SPACE_SCALE: f32 {
    SPACE_XXS = 2.0,
    SPACE_XS = 4.0,
    SPACE_S = 6.0,
    SPACE_M = 8.0,
    SPACE_L = 10.0,
    SPACE_XL = 12.0,
    SPACE_XXL = 16.0,
    SPACE_3XL = 20.0,
    SPACE_4XL = 24.0,
    SPACE_5XL = 32.0,
});

pub const BORDER_S: f32 = 1.0;
pub const FOCUS_WIDTH: f32 = 2.0;
pub const FOCUS_OFFSET: f32 = 1.0;

scale!(RADIUS_SCALE: f32 {
    RADIUS_XXS = 2.0,
    RADIUS_XS = 4.0,
    RADIUS_S = 6.0,
    RADIUS_M = 7.0,
    RADIUS_L = 8.0,
    RADIUS_XL = 12.0,
});

pub const ICON_XS: f32 = 12.0;
pub const ICON_S: f32 = 14.0;
pub const ICON_M: f32 = 16.0;

pub const MOTION_SMALL: Spring = Spring::new(0.25, 0.0);
pub const MOTION_LARGE: Spring = Spring::new(0.32, 0.0);
