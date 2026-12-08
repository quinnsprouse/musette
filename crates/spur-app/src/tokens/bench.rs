use super::SPACE_XXL;
use super::palette::rgb;
use rune::Color;

// why: the test bench's own window: one stage and one deck, with room for every row while Tune is closed.
pub const BENCH_WINDOW: (f32, f32) = (1320.0, 780.0);
pub const BENCH_MIN_WINDOW: (f32, f32) = (1280.0, 720.0);
// why: the open bar, its shadow and some air below it.
pub const BENCH_STAGE_HEIGHT: f32 = 280.0;
// why: the top of a screen with a film on it: darker than any window, so the glass's dark stand-in still reads as a shape.
pub fn bench_stage() -> Color {
    rgb(0x0A0A0C)
}
// why: wide enough for the longest row label, "Workout", "Sensors", "Overlay", in the deck's text.
pub const BENCH_LABEL_COLUMN: f32 = 84.0;
pub const BENCH_PAD: f32 = SPACE_XXL;
// why: the timeline's track is the thing dragged most, so it is taller than a control: tall enough to tell a hard block from an easy one and to hit without aiming. The bars stand under the handle, the moment dots under the bars.
pub const BENCH_TRACK_HEIGHT: f32 = BENCH_DOT_TOP + BENCH_DOT;
pub const BENCH_BARS_TOP: f32 = 6.0;
pub const BENCH_BARS_HEIGHT: f32 = 30.0;
pub const BENCH_DOT_TOP: f32 = BENCH_BARS_TOP + BENCH_BARS_HEIGHT + 4.0;
pub const BENCH_BAR_MIN: f32 = 3.0;
pub const BENCH_BASELINE: f32 = 1.0;
pub const BENCH_PLAYHEAD: f32 = 2.0;
pub const BENCH_HANDLE: f32 = 10.0;
pub const BENCH_DOT: f32 = 4.0;
// why: what the track is drawn at before its first layout reports its width.
pub const BENCH_TRACK_GUESS: f32 = 700.0;
// why: "188:53 / 240:00" at the time step, so the clock never nudges the track as its digits change.
pub const BENCH_TIME_COLUMN: f32 = 112.0;
// why: wide enough for the longest motion value's name, "Pill digits, duration", so the steppers line up in their columns.
pub const BENCH_KNOB_COLUMN: f32 = 156.0;
pub const BENCH_VALUE_COLUMN: f32 = 56.0;
pub const BENCH_KNOB_COLUMNS: usize = 3;
