use rune::Color;

fn channel(byte: u8) -> f32 {
    rune::color::srgb_decode(f32::from(byte) / 255.0)
}

pub(super) fn rgb(value: u32) -> Color {
    let [_, r, g, b] = value.to_be_bytes();
    Color {
        r: channel(r),
        g: channel(g),
        b: channel(b),
        a: 1.0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    Light,
    Dark,
}

impl Scheme {
    pub fn from_dark(dark: bool) -> Self {
        if dark { Self::Dark } else { Self::Light }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contrast {
    Standard,
    Increased,
}

impl Contrast {
    pub fn from_increased(increased: bool) -> Self {
        if increased {
            Self::Increased
        } else {
            Self::Standard
        }
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub scheme: Scheme,
    pub background: Color,
    pub panel: Color,
    pub control: Color,
    pub card_top: Color,
    pub text: Color,
    pub nav_text: Color,
    pub secondary: Color,
    pub column: Color,
    pub tertiary: Color,
    pub muted: Color,
    pub icon: Color,
    pub faint: Color,
    pub disabled: Color,
    pub nav_cell: Color,
    pub nav_selected: Color,
    pub avatar: Color,
    pub hover: Color,
    pub pressed: Color,
    pub selected: Color,
    pub line: Color,
    pub row_line: Color,
    pub card_border: Color,
    pub accent: Color,
    pub accent_pressed: Color,
    pub on_accent: Color,
    pub warning: Color,
    pub success: Color,
    pub neutral: Color,
    pub danger: Color,
    pub danger_text: Color,
    pub success_text: Color,
    pub warning_text: Color,
    pub(super) shadow: Color,
    pub(super) ring: Color,
}

impl Palette {
    pub fn new(scheme: Scheme, contrast: Contrast) -> Self {
        let palette = match scheme {
            Scheme::Light => Self::light(),
            Scheme::Dark => Self::dark(),
        };
        match contrast {
            Contrast::Standard => palette,
            Contrast::Increased => palette.with_increased_contrast(),
        }
    }

    fn light() -> Self {
        Self {
            scheme: Scheme::Light,
            background: rgb(0xF4F4F5),
            panel: rgb(0xFFFFFF),
            control: rgb(0xF1F1F2),
            card_top: rgb(0xF7F7F8),
            text: rgb(0x141414),
            nav_text: rgb(0x2B2B30),
            secondary: rgb(0x45454B),
            column: rgb(0x3F3F45),
            tertiary: rgb(0x5E5E64),
            muted: rgb(0x6A6A6F),
            icon: rgb(0x55555C),
            faint: rgb(0x8A8A90),
            disabled: rgb(0xC4C4C9),
            nav_cell: rgb(0xF5F5F5),
            nav_selected: rgb(0xE5E5E6),
            avatar: rgb(0xE4E4E7),
            hover: rgb(0xF0F0F2),
            pressed: rgb(0xE8E8EA),
            selected: rgb(0xE8F0FC),
            line: rgb(0xF0F0F0),
            row_line: rgb(0xF6F6F6),
            card_border: rgb(0xE8E8E8),
            accent: rgb(0x2563EB),
            accent_pressed: rgb(0x1D4FD8),
            on_accent: rgb(0xFFFFFF),
            warning: rgb(0xC47900),
            success: rgb(0x2E8F57),
            neutral: rgb(0x7C7C82),
            danger: rgb(0xE5484D),
            danger_text: rgb(0xBC2A30),
            success_text: rgb(0x1F7A47),
            warning_text: rgb(0x8A5B00),
            shadow: rgb(0x000000),
            ring: rgb(0x000000).alpha(0.059),
        }
    }

    fn dark() -> Self {
        Self {
            scheme: Scheme::Dark,
            background: rgb(0x202024),
            panel: rgb(0x29292E),
            control: rgb(0x38383F),
            card_top: rgb(0x303036),
            text: rgb(0xF4F4F5),
            nav_text: rgb(0xDDDDDF),
            secondary: rgb(0xC7C7CD),
            column: rgb(0xC7C7CD),
            tertiary: rgb(0xB6B6BF),
            muted: rgb(0xA5A5AE),
            icon: rgb(0xB6B6BF),
            faint: rgb(0x8A8A93),
            disabled: rgb(0x686870),
            nav_cell: rgb(0x38383F),
            nav_selected: rgb(0x38383F),
            avatar: rgb(0x414147),
            hover: rgb(0x323239),
            pressed: rgb(0x3A3A42),
            selected: rgb(0x304666),
            line: rgb(0x414147),
            row_line: rgb(0x34343A),
            card_border: rgb(0x494950),
            accent: rgb(0x8AB8FF),
            accent_pressed: rgb(0xA8CBFF),
            on_accent: rgb(0x10161F),
            warning: rgb(0xE5A32B),
            success: rgb(0x4CB877),
            neutral: rgb(0x9A9AA2),
            danger: rgb(0xF0696E),
            danger_text: rgb(0xFF8A8E),
            success_text: rgb(0x6FD296),
            warning_text: rgb(0xF0BC5A),
            shadow: rgb(0x000000),
            ring: rgb(0xFFFFFF).alpha(0.06),
        }
    }

    fn with_increased_contrast(self) -> Self {
        Self {
            secondary: self.text,
            tertiary: self.secondary,
            muted: self.secondary,
            icon: self.secondary,
            faint: self.tertiary,
            line: self.muted,
            row_line: self.muted,
            card_border: self.muted,
            ..self
        }
    }

    // why: the pattern names every role, so a new one doesn't compile until the Design/Tokens page shows it.
    pub fn swatches(self) -> [(&'static str, Color); 32] {
        macro_rules! roles {
            ($($role:ident),+ $(,)?) => {{
                let Palette { scheme: _, shadow: _, ring: _, $($role),+ } = self;
                [$((stringify!($role), $role)),+]
            }};
        }
        roles!(
            background,
            panel,
            control,
            card_top,
            text,
            nav_text,
            secondary,
            column,
            tertiary,
            muted,
            icon,
            faint,
            disabled,
            nav_cell,
            nav_selected,
            avatar,
            hover,
            pressed,
            selected,
            line,
            row_line,
            card_border,
            accent,
            accent_pressed,
            on_accent,
            warning,
            success,
            neutral,
            danger,
            danger_text,
            success_text,
            warning_text,
        )
    }
}
