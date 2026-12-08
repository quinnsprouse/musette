use super::{
    MOTION_LARGE, MOTION_SMALL, Palette, RADIUS_L, RADIUS_S, RADIUS_XL, RADIUS_XS, RADIUS_XXS,
    Scheme, TEXT_CELL, TEXT_L, TEXT_M, TEXT_S, TEXT_XL, TEXT_XS, WEIGHT_MEDIUM, WEIGHT_REGULAR,
};
use rune::Color;
use rune_kit::{Kit, kit::Palette as KitColors};

fn surfaces(c: &mut KitColors, p: Palette) {
    c.page = p.background;
    c.bg_base = p.panel;
    c.bg_deep = p.background;
    c.layer_01 = p.panel;
    c.layer_02 = p.control;
    c.layer_03 = p.avatar;
    c.layer_04 = p.pressed;
    c.bg_inverse = p.text;
    c.bg_contrast = p.text;
    c.bg_button_neutral = p.panel;
    c.bg_icon_button_contrast = p.accent;
    c.bg_accent = p.accent;
    c.surface_base = p.control;
    c.surface_weak = p.control;
    c.surface_hover = p.hover;
    c.surface_raised = p.panel;
    c.surface_raised_base = p.panel;
    c.surface_raised_hover = p.hover;
    c.surface_float = p.text;
    c.surface_disabled = p.control;
}

fn text_and_icons(c: &mut KitColors, p: Palette) {
    c.submit_fg = p.on_accent;
    c.submit_icon = p.on_accent;
    c.text_base = p.text;
    c.text_muted = p.secondary;
    c.text_faint = p.muted;
    c.text_inverse = p.panel;
    c.text_contrast = p.panel;
    c.text_accent = p.accent;
    c.text_strong = p.text;
    c.text_weak = p.secondary;
    c.text_invert_strong = p.panel;
    c.std_text = p.text;
    c.icon_base = p.text;
    c.icon_muted = p.icon;
    c.icon_faint = p.faint;
    c.icon_inverse = p.panel;
    c.icon_contrast = p.on_accent;
    c.icon_accent = p.accent;
    c.icon_weaker = p.faint;
    c.std_icon = p.icon;
    c.std_icon_invert = p.panel;
    c.std_icon_strong = p.text;
}

fn borders_and_states(c: &mut KitColors, p: Palette) {
    c.border_muted = p.row_line;
    c.border_base = p.card_border;
    c.border_strong = p.card_border;
    c.border_focus = p.accent;
    c.border_weak = p.line;
    c.border_hover = p.card_border;
    c.border_active = p.accent;
    c.border_disabled = p.line;
    c.std_border = p.card_border;
    c.hover = p.hover;
    c.pressed = p.pressed;
    c.submit_highlight = Color::TRANSPARENT;
    c.submit_hover = p.accent_pressed;
    c.contrast_pressed = p.accent_pressed;
    c.success.fg = p.success_text;
    c.success.icon = p.success;
    c.warning.fg = p.warning_text;
    c.warning.icon = p.warning;
    c.danger.fg = p.danger_text;
    c.danger.icon = p.danger;
    c.info.fg = p.accent;
    c.info.icon = p.accent;
}

fn elevation(kit: &mut Kit, p: Palette) {
    kit.elevation.raised = p.elevation_control().to_vec();
    kit.elevation.button_neutral = p.elevation_control().to_vec();
    kit.elevation.floating = p.elevation_panel().to_vec();
    kit.elevation.md = p.elevation_panel().to_vec();
    kit.elevation.overlay = p.elevation_overlay().to_vec();
}

fn typography(kit: &mut Kit) {
    let regular = TEXT_M.style(WEIGHT_REGULAR);
    let medium = TEXT_M.style(WEIGHT_MEDIUM);
    kit.ty.ui = regular.lh(TEXT_XL.line);
    kit.ty.ui_medium = medium.lh(TEXT_XL.line);
    kit.ty.ui_compact = regular;
    kit.ty.small = TEXT_XS.style(WEIGHT_REGULAR);
    kit.ty.small_medium = TEXT_XS.style(WEIGHT_MEDIUM);
    kit.ty.body = TEXT_L.style(WEIGHT_REGULAR);
    kit.ty.body_medium = TEXT_L.style(WEIGHT_MEDIUM);
    kit.ty.text_small = TEXT_CELL.style(WEIGHT_REGULAR);
    kit.ty.text_small_medium = TEXT_CELL.style(WEIGHT_MEDIUM);
    kit.ty.text_xsmall = TEXT_S.style(WEIGHT_REGULAR);
    kit.ty.text_xsmall_medium = TEXT_S.style(WEIGHT_MEDIUM);
    kit.ty.mono = TEXT_S.style(WEIGHT_REGULAR).mono();
}

fn shape_and_motion(kit: &mut Kit) {
    kit.radius.xs = RADIUS_XXS;
    kit.radius.sm = RADIUS_XS;
    kit.radius.md = RADIUS_S;
    kit.radius.lg = RADIUS_L;
    kit.radius.xl = RADIUS_XL;
    kit.motion.control = MOTION_SMALL;
    kit.motion.overlay = MOTION_SMALL;
    kit.motion.disclosure = MOTION_LARGE;
}

pub fn kit(p: Palette) -> Kit {
    let mut kit = Kit::neutral(p.scheme == Scheme::Dark);
    surfaces(&mut kit.c, p);
    text_and_icons(&mut kit.c, p);
    borders_and_states(&mut kit.c, p);
    elevation(&mut kit, p);
    typography(&mut kit);
    shape_and_motion(&mut kit);
    kit
}
