mod bar;
mod carry;
mod glass;
mod hint;
mod ink;
mod morph;
mod motion;
mod notice;
mod numeric;
mod tuning;

pub use bar::*;
pub use carry::*;
pub use glass::*;
pub use hint::*;
pub use ink::*;
pub use morph::*;
pub use motion::*;
pub use notice::*;
pub use numeric::*;
pub use tuning::*;

use super::{ICON_M, SPACE_M, SPACE_S, SPACE_XL, SPACE_XS};
use rune::SystemMaterial;

// why: the panel is a strip as wide as the screen and this high, room for the open bar and its shadow, so the pill never resizes it; resizing rebuilds the drawing surface. The width is the stage tests and stories stand it in, and the widest the glass's holder ever needs to be.
pub const OVERLAY_PANEL: (f32, f32) = (1240.0, 160.0);
// why: how far the glass rests from the side of the screen at a corner.
pub const PILL_INSET: f32 = SPACE_XL;
// why: a story at the left or right spot stands in a panel narrow enough for the Playground's stage at the window's default size, so its open bar is seen whole at its edge; the bar of the motion stories' ride is about 890 wide.
pub const STORY_SIDE_PANEL: (f32, f32) = (940.0, 160.0);
// why: the gap between the panel's edge (under the menu bar, or the foot of the screen) and the pill.
pub const PILL_TOP: f32 = SPACE_M;
pub const PILL_HEIGHT: f32 = 40.0;
pub const PILL_RADIUS: f32 = PILL_HEIGHT / 2.0;
pub const PILL_PAD_X: f32 = SPACE_XL;
// why: the quiet pill on the boards sits a little looser on the right, where the last number ends.
pub const PILL_PAD_RIGHT: f32 = 16.0;
pub const PILL_GAP: f32 = SPACE_XL;
pub const PILL_MARK_GAP: f32 = 10.0;
// why: the countdown carries its chip's padding on both sides, so the gaps beside it are that much smaller and the digits sit where the boards put them.
pub const PILL_LEAD_MARK_GAP: f32 = PILL_MARK_GAP - PILL_CHIP_PAD_X;
pub const PILL_LEAD_GAP: f32 = PILL_GAP - PILL_CHIP_PAD_X;
pub const PILL_ICON: f32 = 22.0;
pub const PILL_SMALL_ICON: f32 = ICON_M;
pub const PILL_READING_GAP: f32 = SPACE_S;
pub const PILL_DIVIDER: (f32, f32) = (1.0, 18.0);
// why: the black-on-white countdown of a short block's last seconds; a chip just larger than the digits.
pub const PILL_CHIP_HEIGHT: f32 = 26.0;
pub const PILL_CHIP_PAD_X: f32 = SPACE_S;
pub const PILL_CHIP_RADIUS: f32 = PILL_CHIP_HEIGHT / 2.0;
// why: the nudge chip beside power: an arrow and "to 245 W", black on white.
pub const NUDGE_HEIGHT: f32 = 24.0;
pub const NUDGE_PAD_X: f32 = 9.0;
pub const NUDGE_GAP: f32 = SPACE_XS;
pub const NUDGE_ICON: f32 = 12.0;
pub const NUDGE_RADIUS: f32 = NUDGE_HEIGHT / 2.0;
// why: the free-ride and numbers-only notes sit after the numbers, at most this wide.
pub const PILL_NOTE_WIDTH: f32 = 240.0;
// why: Liquid Glass on macOS 26; step 2's ride over film decides between this and the popover material.
pub const PILL_MATERIAL: SystemMaterial = SystemMaterial::Glass;

// why: the stories ride at the boards' FTP and maximum heart rate, so targets and zone tags read as drawn.
pub const BOARD_FTP_WATTS: u32 = 245;
pub const BOARD_MAX_HEART_RATE: u32 = 188;
