// why: the bar opens for the last ten seconds of a block and the first eight of the next, from the presence board.
pub const BAR_BEFORE_END_MS: u64 = 10_000;
pub const BAR_AFTER_START_MS: u64 = 8_000;
pub const LONG_BLOCK_INVERT_MS: u64 = 10_000;
pub const SHORT_BLOCK_INVERT_MS: u64 = 3_000;

pub const FINISH_BAR_MS: u64 = 20_000;
pub const FREE_RIDE_AFTER_MS: u64 = 60_000;

// why: a finish line this far before the planned end is a quit, which gets no celebration.
pub const EARLY_QUIT_MS: u64 = 5_000;

pub const NUDGE_AFTER_MS: u64 = 5_000;
pub const NUDGE_OFF_PERMILLE: u32 = 50;

// why: from the plan; the probe ride can widen or narrow it.
pub const SPLIT_WINDOW_MS: u64 = 3_000;

// why: finding Zwift is said once, for this long, before the pill goes on to the numbers; only ever outside a workout, where nothing on the pill is timed.
pub const CONNECTED_MS: u64 = 1_800;

// why: how long a launch keeps the pill in view with Zwift closed: long enough to see it arrive and read its one line, short enough that it is gone before the rider turns to anything else.
pub const PEEK_MS: u64 = 2_600;

// why: provisional; covers a watt of rounding between Zwift's FTP sums and ours, with room to spare.
pub const TARGET_NOTICE_TOLERANCE_WATTS: u32 = 5;

// why: how far Musette's clock is allowed to be from Zwift's when a target or a reading is matched to a block.
pub const LEARN_GUARD_MS: u64 = 5_000;

// why: how long a rider is given to reach a new target before their power is read as holding it.
pub const LEARN_SETTLE_MS: u64 = 15_000;
