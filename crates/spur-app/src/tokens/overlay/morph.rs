use rune::Spring;

// why: the motion table, one row per kind of change, after the Dynamic Island lesson: values set by hand for each from-to pair, because there are only a few. The glass picks its easing first and its length second; the content rides a lighter curve of about the same length so the two read as one thing.

// why: the pill growing into the bar, the event of the ride. About 600 points of width change: at bounce 0.18 the overshoot is about 1.5% of it, a few points, felt more than seen.
pub const GLASS_OPEN: Spring = Spring::new(0.5, 0.18);
// why: folding back is quicker and calmer than opening, as exits are; the bar has been read and the film comes back.
pub const GLASS_CLOSE: Spring = Spring::new(0.42, 0.12);
// why: a small change in place (the nudge chip making room, a word that is wider): small views get more bounce so the change is noticed at all, and the overshoot is a point or two.
pub const GLASS_WITHIN: Spring = Spring::new(0.35, 0.25);

// why: the glass's width leads its height, as Rune's own morph does (its x axis on 0.78 of the spring's length), so a widening glass makes room first; the travelling mark keeps that pace.
pub const WIDTH_LEAD: f32 = 0.78;

// why: what leaves is held where it was and both are on screen together; it fades with blur while it scales toward the new size, up with a growing glass, down with a shrinking one.
pub const LEAVE_BLUR: f32 = 4.0;
pub const PILL_LEAVE_SCALE: f32 = 1.1;
pub const BAR_LEAVE_SCALE: f32 = 0.9;
// why: the leaving pill's fade, the length the lessons clamp a large change to (0.15 to 0.27 s); the bench tunes it.
pub const CONTENT_FADE: f32 = 0.2;
// why: the wide bar leaves a little sooner than the pill does, so its row is gone before the glass closes over it and before the travelling mark crosses the old countdown (0.14 s at the default fade).
pub const BAR_LEAVE_SHARE: f32 = 0.7;

// why: what arrives starts a little small, faint and soft, a beat after the glass starts, and settles on the glass's own spring.
pub const ENTER_BLUR: f32 = 4.0;
pub const BAR_ENTER_SCALE: f32 = 0.94;
pub const BAR_ENTER_DELAY: f32 = 0.05;
// why: lead, caption, each reading, then the tail, each this long after the one before: tens of milliseconds, read as one gesture from left to right.
pub const BAR_STAGGER: f32 = 0.03;
pub const PILL_ENTER_SCALE: f32 = 0.9;
pub const PILL_ENTER_DELAY: f32 = 0.08;
// why: the pill is small, so it lands with a little more bounce than the bar did.
pub const PILL_ENTER: Spring = Spring::new(0.42, 0.25);

// why: the chip of the last seconds fills white and its digits turn black on a short colour spring, not a cut.
pub const CHIP_COLOUR: Spring = Spring::new(0.24, 0.0);

// why: a mark that changes (a new effort at a block boundary, paused, waiting, done) swaps in place: up from half size, soft and faint, quickly.
pub const ICON_SWAP_SCALE: f32 = 0.5;
pub const ICON_SWAP_BLUR: f32 = 4.0;
pub const ICON_ENTER: Spring = Spring::new(0.35, 0.3);
pub const ICON_EXIT: Spring = Spring::new(0.18, 0.0);
// why: the finish is seen once a workout, so its mark may land with more bounce.
pub const DONE_ENTER: Spring = Spring::new(0.4, 0.3);
// why: waiting and reconnecting mean "still looking", so their mark is a ring of ten short marks with the brightest stepping round it once a second and two fainter ones behind it. Each mark's strength through one turn is these steps; it is drawn ten times a second, so a long wait for Zwift costs ten frames a second, not sixty. Under Reduce Motion every mark holds the one still strength.
pub const ORBIT_MARKS: u8 = 10;
pub const ORBIT_PERIOD: f32 = 1.0;
pub const ORBIT: &[(f32, f32)] = &[
    (0.0, 1.0),
    (0.099, 1.0),
    (0.1, 0.76),
    (0.199, 0.76),
    (0.2, 0.54),
    (0.299, 0.54),
    (0.3, 0.36),
    (1.0, 0.36),
];
pub const ORBIT_STILL: f32 = 0.6;
pub const ORBIT_FPS: f32 = 10.0;

// why: the nudge chip is wiped in from its leading edge, beside power, at the pace the pill widens to make room, so it never lies over the heart rate it pushes aside; its arrow comes in a few points along the way it points. It leaves sooner than it came.
pub const NUDGE_FROM: f32 = 0.9;
pub const NUDGE_BLUR: f32 = 4.0;
pub const NUDGE_ENTER: Spring = Spring::new(0.35, 0.2);
pub const NUDGE_EXIT: Spring = Spring::new(0.18, 0.0);
pub const NUDGE_ARROW_TRAVEL: f32 = 3.0;

// why: a number that becomes a dash and back, a target or a caption that changes at a block boundary: replaced in place, soft for a moment; never for an ordinary new value. The old words leave fast and well blurred, so two texts are never read at once.
pub const REPLACE_ENTER: Spring = Spring::new(0.26, 0.0);
pub const REPLACE_EXIT: Spring = Spring::new(0.12, 0.0);
pub const REPLACE_LEAVE_SCALE: f32 = 0.96;
pub const REPLACE_LEAVE_BLUR: f32 = 4.0;
// why: a reading turning grey when it is held, and back, and the profile's current block moving on.
pub const TONE_COLOUR: Spring = Spring::new(0.4, 0.0);

// why: the pill lives at the screen's edge and comes from it. It slides out from behind the edge at its spot, a touch small and soft, and lands with a little bounce, the one flourish it has, so opening Musette is seen to have worked. It goes back the same way, quicker and with no bounce, as exits do.
pub const HIDE_SCALE: f32 = 0.9;
pub const HIDE_BLUR: f32 = 4.0;
pub const HIDE: Spring = Spring::new(0.3, 0.0);
pub const SHOW: Spring = Spring::new(0.6, 0.3);
// why: how far past its own height the glass starts, so its shadow is behind the edge too.
pub const EDGE_CLEAR: f32 = 12.0;
// why: the panel's window fades out for as long as the glass takes to leave, and goes when it has; nothing of Musette is left over the rider's other work.
pub const PANEL_LEAVE_S: f32 = 0.3;
// why: a launch waits this long before the pill comes in, so it arrives on a screen that has finished drawing the app's start.
pub const LAUNCH_BEAT_MS: u64 = 250;
// why: Rune shows a window with its motion already settled, so the window comes up empty and the glass enters this long after, a few frames, on a window that is drawing.
pub const RISE_BEAT_MS: u64 = 80;

// why: where content anchors its scale, in units of its own size: the side of the glass that does not move.
pub const ANCHOR_START: f32 = 0.0;
pub const ANCHOR_MIDDLE: f32 = 0.5;
pub const ANCHOR_END: f32 = 1.0;
