// why: the bench's motion steppers: one press moves a value by its step, and it stays inside bounds a spring can run in and a person would still call motion.
pub const DURATION_STEP: f32 = 0.02;
pub const DURATION_LEAST: f32 = 0.1;
pub const DURATION_MOST: f32 = 1.2;
pub const BOUNCE_STEP: f32 = 0.05;
pub const BOUNCE_LEAST: f32 = 0.0;
pub const BOUNCE_MOST: f32 = 0.6;
pub const FADE_STEP: f32 = 0.01;
pub const FADE_LEAST: f32 = 0.08;
pub const FADE_MOST: f32 = 0.5;
pub const TRAVEL_STEP: f32 = 1.0;
pub const TRAVEL_LEAST: f32 = 0.0;
pub const TRAVEL_MOST: f32 = 16.0;

// why: slow motion stretches every motion by these factors, never the ride's clock.
pub const SLOW_HALF: f32 = 0.5;
pub const SLOW_QUARTER: f32 = 0.25;
pub const SLOW_TENTH: f32 = 0.1;

// why: the bench's open-and-close loop, at full speed: long enough for the bar to settle and be read for a moment before it folds; slow motion stretches it by the same factor.
pub const BAR_LOOP_S: f32 = 2.0;
// why: a stepped value is rounded to thousandths, finer than any step, so ten presses up and ten down land where they began.
pub const TUNING_GRAIN: f32 = 1000.0;
