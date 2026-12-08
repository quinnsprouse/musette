use super::super::{SPACE_M, SPACE_XS, SPACE_XXS};

// why: the open bar, 72 high with corners of a third of that, so it reads as a bar and not a long pill. Each reading sits in a slot measured for its widest digits, so a ticking number never moves its neighbours, and one gap separates every group.
pub const BAR_HEIGHT: f32 = 72.0;
// why: every bar is this wide whatever it shows, so a block change or the finish never moves the glass's edges; the caption takes whatever room the other groups leave.
pub const BAR_WIDTH: f32 = 975.0;
pub const BAR_RADIUS: f32 = 24.0;
pub const BAR_PAD_LEFT: f32 = 20.0;
pub const BAR_PAD_RIGHT: f32 = BAR_PAD_LEFT;
// why: the clear air between two groups at their widest, as between the readings on the settings board.
pub const BAR_GAP: f32 = 20.0;
pub const BAR_MARK_GAP: f32 = SPACE_M;
pub const BAR_ICON: f32 = 30.0;
// why: each reading's icon sits centred in a cell of one width, so the numbers line up; the glyphs are sized to weigh the same, the heart smallest because it fills its box.
pub const BAR_SMALL_ICON: f32 = 20.0;
pub const BAR_BOLT_ICON: f32 = 20.0;
pub const BAR_HEART_ICON: f32 = 18.0;
pub const BAR_CADENCE_ICON: f32 = 20.0;
// why: a hairline on each side of the readings splits the bar into where the rider is, how they are doing and the whole workout. It stands in the middle of the gap every group keeps, so it adds no width.
pub const BAR_RULE: (f32, f32) = (1.0, 28.0);
pub const BAR_RULE_GAP: f32 = (BAR_GAP - BAR_RULE.0) / 2.0;
pub const BAR_READING_GAP: f32 = SPACE_M;
// why: the countdown's chip reaches this far past the widest digits of its shape (tests/app/ride/bar.rs measures it), as the boards' "0:08" chip does.
pub const BAR_CHIP_PAD: f32 = SPACE_M;
pub const BAR_CHIP_HEIGHT: f32 = 56.0;
pub const BAR_CHIP_RADIUS: f32 = 15.0;
pub const BAR_ESTIMATE_GAP: f32 = SPACE_XXS;
pub const BAR_CAPTION_GAP: f32 = SPACE_XXS;
// why: a workout's name is the one caption the rider's file chooses; past this it is cut.
pub const BAR_TITLE_MAX: f32 = 180.0;
// why: the inline icon of the next block's effort in "Next · Threshold".
pub const BAR_CAPTION_ICON: f32 = 15.0;
pub const BAR_CAPTION_ICON_GAP: f32 = SPACE_XS;
// why: each reading's slot holds at least this many digits, measured as 8s, and what follows them; power and heart rate sit in three, cadence in two, so a cadence over a hundred is the one reading that widens its slot.
pub const BAR_POWER_DIGITS: usize = 3;
pub const BAR_HEART_DIGITS: usize = 3;
pub const BAR_CADENCE_DIGITS: usize = 2;
pub const BAR_TREND_ICON: f32 = 14.0;
// why: the arrow belongs to the target it follows, so it sits closer than the reading's own gap.
pub const BAR_TREND_GAP: f32 = SPACE_XXS;
// why: the reading's row centres the arrow on the large digits; this lowers it onto the middle of the smaller target beside them.
pub const BAR_TREND_DROP: f32 = 7.0;
// why: the workout profile, measured off the boards: a small quiet chart, one bar per block, widths by duration, heights by target, the tallest exactly the chart's height.
pub const PROFILE_WIDTH: f32 = 152.0;
pub const PROFILE_HEIGHT: f32 = 26.0;
// why: the lowest target still reads as a block, as the boards' warm-up squares do.
pub const PROFILE_MIN: f32 = 6.0;
pub const PROFILE_GAP: f32 = SPACE_XXS;
pub const PROFILE_RADIUS: f32 = SPACE_XXS;
// why: a block never draws narrower than a dot or wider than a few blocks' worth, so a workout of a few long blocks still reads as a small chart, not a slab.
pub const PROFILE_BAR_MIN: f32 = 3.0;
pub const PROFILE_BAR_MAX: f32 = 40.0;
// why: past this many blocks the gaps would eat the chart, so the bars touch.
pub const PROFILE_GAPPED_MAX: usize = 40;
pub const TAIL_GAP: f32 = 7.0;
// why: free ride, numbers only and Done keep the profile's room so the bar is one width per kind; a longer line widens the tail past it.
pub const TAIL_WIDTH: f32 = PROFILE_WIDTH;
// why: a chip pads, and a block rounds, both of its sides.
pub const BOTH_SIDES: f32 = 2.0;
// why: device pixels per point on a Retina screen; profile blocks land on whole pixels so no edge smears across two.
pub const RETINA: f32 = 2.0;
