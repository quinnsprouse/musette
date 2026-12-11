use super::palette::{Contrast, rgb};
use super::{BORDER_S, FOCUS_WIDTH};
use rune::{Color, Shadow};

const WHITE: u32 = 0xFF_FFFF;
const BLACK: u32 = 0x00_0000;

// why: the board writes a see-through colour as eight hex digits; this keeps its last two as written.
fn tint(value: u32, strength: u8) -> Color {
    rgb(value).alpha(f32::from(strength) / 255.0)
}

// why: Settings is dark in both appearances, as the pill is: it is open for seconds beside the film, and its board has no light twin. Each colour is the board's own value, most of them white at a strength over the window.
#[derive(Clone, Copy)]
pub struct SettingsInk {
    pub window: Color,
    pub text: Color,
    // why: a section's note, a zone's range, the status card's second line.
    pub secondary: Color,
    // why: a tab, a segment or a position that is not the chosen one.
    pub dim: Color,
    // why: the unit after a number: "W", "bpm".
    pub unit: Color,
    pub line: Color,
    pub panel: Color,
    pub tabs: Color,
    // why: the chosen tab, segment and position card.
    pub picked: Color,
    pub card_picked: Color,
    // why: a number's field, the segments inside a panel, the small screen of a position card.
    pub well: Color,
    pub well_edge: Color,
    pub keycap: Color,
    pub keycap_edge: Color,
    pub hover: Color,
    pub switch_off: Color,
    pub knob_on: Color,
    // why: the knob of a switch that can't be turned now.
    pub disabled: Color,
    pub small_pill: Color,
    // why: the heart-rate scale is five greys, Z1 to Z5, because colour belongs to power.
    pub scale: [Color; 5],
}

pub fn settings_ink(contrast: Contrast) -> SettingsInk {
    let text = rgb(0xED_EDED);
    let ink = SettingsInk {
        window: rgb(0x1C_1C1E),
        text,
        secondary: rgb(0xA0_A0A0),
        dim: tint(WHITE, 0x99),
        unit: tint(WHITE, 0xA6),
        line: tint(WHITE, 0x14),
        panel: tint(WHITE, 0x0A),
        tabs: tint(WHITE, 0x0F),
        picked: tint(WHITE, 0x26),
        card_picked: tint(WHITE, 0x14),
        well: tint(BLACK, 0x59),
        well_edge: tint(WHITE, 0x24),
        keycap: tint(WHITE, 0x14),
        keycap_edge: tint(WHITE, 0x1F),
        hover: tint(WHITE, 0x0F),
        switch_off: tint(WHITE, 0x24),
        knob_on: rgb(0x1C_1C1E),
        disabled: tint(WHITE, 0x59),
        small_pill: tint(WHITE, 0x59),
        scale: [
            tint(WHITE, 0x2E),
            tint(WHITE, 0x52),
            tint(WHITE, 0x80),
            tint(WHITE, 0xB3),
            rgb(WHITE),
        ],
    };
    match contrast {
        Contrast::Standard => ink,
        // why: Increase Contrast lifts every grey word to the text colour and every faint edge to one that is seen.
        Contrast::Increased => SettingsInk {
            secondary: text,
            dim: text,
            unit: text,
            line: tint(WHITE, 0x59),
            well_edge: tint(WHITE, 0x99),
            keycap_edge: tint(WHITE, 0x99),
            switch_off: tint(WHITE, 0x59),
            ..ink
        },
    }
}

impl SettingsInk {
    // why: the line between two rows of a panel, drawn inside the lower row's top edge so the row keeps its height.
    pub fn rule(self) -> Shadow {
        Shadow {
            y: BORDER_S,
            color: self.line,
            inset: true,
            ..Shadow::default()
        }
    }

    // why: the line under the title band, drawn inside its foot.
    pub fn underline(self) -> Shadow {
        Shadow {
            y: -BORDER_S,
            color: self.line,
            inset: true,
            ..Shadow::default()
        }
    }
}

// why: the chosen position card and a field being typed in wear a text-coloured edge this thick on the board.
pub const SETTINGS_EDGE: f32 = 1.5;
pub const SETTINGS_FOCUS: f32 = FOCUS_WIDTH;
