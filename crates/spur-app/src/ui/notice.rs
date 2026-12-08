use super::controls::{label, status_dot};
use crate::tokens::{self, Palette};
use rune::{El, row};

pub fn notice(
    key: impl Into<String>,
    message: impl Into<String>,
    actions: impl IntoIterator<Item = El>,
    p: Palette,
) -> El {
    let message = message.into();
    row()
        .key(key)
        .role("alert")
        .label(message.clone())
        .w_full()
        .min_h(tokens::NOTICE)
        .pl(tokens::SPACE_3XL)
        .pr(tokens::SPACE_XL)
        .py(tokens::SPACE_S)
        .gap(tokens::SPACE_M)
        .items_center()
        .box_shadow(p.hairline(p.line))
        .child(status_dot(p.danger, p))
        .child(
            label(message, tokens::TEXT_M, tokens::WEIGHT_REGULAR, p.text)
                .grow(1.0)
                .min_w(0.0)
                .wrap(),
        )
        .child(row().gap(tokens::SPACE_M).children(actions))
}
