use super::super::palette::rgb;
use super::super::{BORDER_S, SPACE_XXS};
use super::{LANDING_EDGE, LANDING_FILL, Lift};
use rune::{Color, Shadow};

// why: an effort's solid colour and the lighter tint of the same hue its details take (colour rule 2 on the icon sheet).
#[derive(Clone, Copy)]
pub struct EffortInk {
    pub base: Color,
    pub tint: Color,
}

// why: the pill is dark in both appearances, because it sits over film whatever the Mac's setting, so it has one set of colours and no light twin.
#[derive(Clone, Copy)]
pub struct PillInk {
    // why: what headless renders and the contrast test draw in place of the glass; the live panel draws the glass instead.
    pub stand_in: Color,
    pub tint: Color,
    // why: full strength, while the pointer is over the pill.
    pub text: Color,
    // why: the resting numbers, about 70% white over the glass (the resting board); 8:1 on the stand-in.
    pub rest: Color,
    // why: captions, units and targets; 7:1 on the stand-in.
    pub secondary: Color,
    // why: a held reading, its icon and a missing one's dash; 5:1 on the stand-in, so nothing on the pill leans on the disabled role.
    pub held: Color,
    // why: a second faint ring inside the glass's edge, shown only while the pointer is over the pill.
    pub lit_edge: Color,
    pub divider: Color,
    // why: the countdown's last seconds and the nudge: contrast, not colour (colour rule 4).
    pub chip: Color,
    // why: the chip before its last seconds: white with no strength, so filling it springs from clear to white instead of through grey.
    pub chip_clear: Color,
    pub on_chip: Color,
    // why: the workout profile's blocks other than the current one; 3.4:1 on the stand-in, the bar for graphics.
    pub profile: Color,
    pub profile_now: Color,
    // why: the outline a held pill would land in: the glass's own dark, barely there, inside a pale edge.
    pub landing: Color,
    pub landing_edge: Color,
    // why: amber marks the flame's core, the bomb's spark, the warm-up sun and, in the open bar, the power bolt (colour rule 3).
    pub amber: Color,
    pub glow: Color,
    // why: in the open bar each reading's icon wears its own colour, so the eye finds power, heart rate or cadence among three white numbers; the quiet pill keeps them white.
    pub power: Color,
    pub heart_rate: Color,
    pub cadence: Color,
    pub recovery: EffortInk,
    pub endurance: EffortInk,
    pub tempo: EffortInk,
    pub sweet_spot: EffortInk,
    pub threshold: EffortInk,
    pub vo2_max: EffortInk,
    pub anaerobic: EffortInk,
}

const fn ink(base: Color, tint: Color) -> EffortInk {
    EffortInk { base, tint }
}

pub fn pill_ink() -> PillInk {
    let amber = rgb(0xFFC53D);
    PillInk {
        stand_in: rgb(0x1C1C20),
        tint: rgb(0x000000).alpha(0.3),
        text: rgb(0xF7F7F8),
        rest: rgb(0xBDBDC3),
        secondary: rgb(0xA6A6AF),
        held: rgb(0x8E8E97),
        lit_edge: rgb(0xFFFFFF).alpha(0.08),
        divider: rgb(0xFFFFFF).alpha(0.2),
        chip: rgb(0xFFFFFF),
        chip_clear: rgb(0xFFFFFF).alpha(0.0),
        on_chip: rgb(0x0B0B0D),
        profile: rgb(0x6E6E77),
        profile_now: rgb(0xFFFFFF),
        landing: rgb(0x0E0E10).alpha(LANDING_FILL),
        landing_edge: rgb(0xFFFFFF).alpha(LANDING_EDGE),
        amber,
        glow: rgb(0xFFE9A8),
        power: amber,
        heart_rate: rgb(0xFF6369),
        cadence: rgb(0x35DCEB),
        // why: threshold's second colour is the amber core, so its tint is never drawn; the table keeps one shape for every effort.
        recovery: ink(rgb(0x3B9EFF), rgb(0xA8D2FF)),
        endurance: ink(rgb(0x35DCEB), rgb(0xB8F3F8)),
        tempo: ink(rgb(0x56EB9B), rgb(0xC8F9DE)),
        sweet_spot: ink(rgb(0xFF8B3E), rgb(0xFFC085)),
        threshold: ink(rgb(0xFF6369), amber),
        vo2_max: ink(rgb(0xF65CB6), rgb(0xFDBAE1)),
        anaerobic: ink(rgb(0x8F63E6), rgb(0xC9BEFF)),
    }
}

// why: a crisp edge, not a soft cloud: one even ring, a one-point contact line and one short drop pulled in under the glass, which falls further the higher the glass stands.
pub fn pill_shadow(lift: Lift) -> [Shadow; 3] {
    let (y, blur, spread) = lift.drop();
    [
        Shadow {
            spread: BORDER_S,
            color: rgb(0xFFFFFF).alpha(0.08),
            ..Shadow::default()
        },
        Shadow {
            y: BORDER_S,
            blur: SPACE_XXS,
            color: rgb(0x000000).alpha(0.3),
            ..Shadow::default()
        },
        Shadow {
            y,
            blur,
            spread,
            color: rgb(0x000000).alpha(0.35),
            ..Shadow::default()
        },
    ]
}
