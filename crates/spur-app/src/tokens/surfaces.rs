use super::{BORDER_S, DOT_RING, Palette, SPACE_M, SPACE_XL, SPACE_XS, SPACE_XXL, SPACE_XXS};
use rune::{Color, Shadow};

impl Palette {
    pub fn elevation_control(self) -> [Shadow; 2] {
        [
            Shadow {
                spread: 0.5,
                color: self.shadow.alpha(0.078),
                ..Shadow::default()
            },
            Shadow {
                y: BORDER_S,
                blur: SPACE_XXS,
                color: self.shadow.alpha(0.078),
                ..Shadow::default()
            },
        ]
    }

    pub fn elevation_panel(self) -> [Shadow; 3] {
        [
            Shadow {
                spread: BORDER_S,
                color: self.ring,
                ..Shadow::default()
            },
            Shadow {
                y: BORDER_S,
                blur: SPACE_XXS,
                color: self.shadow.alpha(0.039),
                ..Shadow::default()
            },
            Shadow {
                y: SPACE_XS,
                blur: SPACE_XL,
                color: self.shadow.alpha(0.031),
                ..Shadow::default()
            },
        ]
    }

    pub fn elevation_overlay(self) -> [Shadow; 2] {
        [
            Shadow {
                spread: BORDER_S,
                color: self.ring,
                ..Shadow::default()
            },
            Shadow {
                y: SPACE_M,
                blur: SPACE_XXL,
                color: self.shadow.alpha(0.18),
                ..Shadow::default()
            },
        ]
    }

    pub fn dot_ring(self, color: Color) -> Shadow {
        Shadow {
            spread: DOT_RING,
            color: color.alpha(0.16),
            ..Shadow::default()
        }
    }

    pub fn leading_hairline(self, color: Color) -> Shadow {
        Shadow {
            x: BORDER_S,
            color,
            inset: true,
            ..Shadow::default()
        }
    }

    pub fn hairline(self, color: Color) -> Shadow {
        Shadow {
            y: -BORDER_S,
            color,
            inset: true,
            ..Shadow::default()
        }
    }
}
