use crate::cases::{
    app_test, assert_accepts, assert_allows, assert_rejects, core, screen, tokens, ui,
};

fn view() -> String {
    ui("shell.rs")
}

fn scale() -> String {
    tokens("scale.rs")
}

#[test]
fn rune_tokens_stay_behind_the_app_tokens() {
    let sources = [
        "use rune::tok::motion;",
        "fn view(){ let step = rune::tok::motion::FAST; }",
    ];
    assert_rejects(&view(), "rune-tokens", &sources);
    assert_accepts(&scale(), &sources);
    assert_accepts(
        &view(),
        &["use rune::toolkit::Thing;", "use crate::tokens::motion;"],
    );
}

#[test]
fn a_kit_comes_from_tokens_kit() {
    let sources = [
        "fn view(){let k = Kit::neutral(true);}",
        "fn view(){let k = rune_kit::Kit::neutral(true);}",
        "fn view(){let k = Kit::from_palette(palette);}",
    ];
    assert_rejects(&view(), "kit-from-tokens", &sources);
    assert_accepts(&scale(), &sources);
    assert_accepts(
        &view(),
        &[
            "fn hold(kit: &rune_kit::Kit) {}",
            "use rune_kit::Kit;",
            "fn view(){let k = ToolKit::new();}",
            "fn view(){let k = tokens::kit(p);}",
        ],
    );
}

#[test]
fn numbers_used_as_lengths_come_from_tokens() {
    let sources = [
        "fn view(){el().gap(8.0);}",
        "fn view(){el().mt(-6.0);}",
        "fn view(){el().gap(if compact { 6.0 } else { 12.0 });}",
        "const GAP: f32 = 14.0;",
        "fn view(){let step = Type { size: 13.0, line: 16.0, tracking: 0.0 };}",
        "fn view(){el().motion(Spring::new(0.6, 0.3));}",
        "fn view(){col().children(vec![el().gap(8.0)]);}",
        "fn view(){let rows = vec![el().gap(8.0); 3];}",
        "fn view(){let name = format!(\"{}\", 1.5);}",
        "fn view(){el().gap(8f32);}",
        "fn view(){el().gap(8 as f32);}",
    ];
    assert_rejects(&view(), "themed-numbers", &sources);
    assert_accepts(&scale(), &sources);
    assert_accepts(
        &view(),
        &[
            "fn view(){el().gap(tokens::SPACE_M);}",
            "fn view(){el().w(0.0);}",
            "fn view(){el().grow(1.0);}",
            "fn view(){el().w(0f32);}",
            "fn view(){el().grow(1 as f32);}",
            "fn view(){el().absolute(0.0, 0.0);}",
            "const PAGE_LINES: usize = 12;",
            "fn view(){let label = format!(\"{} of {}\", 1, count);}",
            "fn view(){let ok = matches!(mode, Mode::List);}",
        ],
    );
}

#[test]
fn a_screen_names_its_own_measurements_in_metrics_constants() {
    let metrics = screen("clients/metrics.rs");
    assert_accepts(
        &metrics,
        &[
            "pub const COLUMN_NAME: f32 = 260.0;",
            "pub(super) const SIZE: (f32, f32) = (300.0, 200.0);",
            "pub const ROW: f32 = 36f32;",
        ],
    );
    assert_rejects(
        &metrics,
        "themed-numbers",
        &[
            "pub fn width() -> f32 { 260.0 }",
            "pub static COLUMN_NAME: f32 = 260.0;",
        ],
    );
    for path in [
        screen("clients/view.rs"),
        screen("clients/metrics/view.rs"),
        ui("icons.rs"),
    ] {
        assert_rejects(
            &path,
            "themed-numbers",
            &["const COLUMN_NAME: f32 = 260.0;"],
        );
    }
}

#[test]
fn authored_colors_belong_in_tokens() {
    let sources = [
        "fn view(){let c = hex(\"#123456\");}",
        "fn view(){let c = Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };}",
        "fn view(){let c = oklch(0.0, 0.0, 0.0);}",
        "fn view(){let c = rgb(0.0, 0.0, 0.0);}",
        "fn view(){let c = rgba(0.0, 0.0, 0.0, 1.0);}",
        "fn view(){let c = srgb(0.0, 0.0, 0.0);}",
        "fn view(){let c = rune::oklch(0.0, 0.0, 0.0);}",
        "fn view(){let c = rune::oklcha(0.0, 0.0, 0.0, 1.0);}",
        "fn view(){let c = Color::new(0.0, 0.0, 0.0, 1.0);}",
        "fn view(){let c = rune::Color::BLACK;}",
    ];
    assert_rejects(&view(), "palette-colors", &sources);
    assert_accepts(&tokens("palette.rs"), &sources);
    assert_accepts(
        &view(),
        &[
            "fn view(){el().fill(p.panel);}",
            "fn view(){let name = TextEdit::new(\"#abc\");}",
            "fn view(){let c = hex(value);}",
            "fn hex(value: u32) -> u32 { value }",
            "fn tint(color: Color) -> Color { color }",
        ],
    );
}

#[test]
fn text_styles_come_from_the_type_scale() {
    let source = "fn view(){let s = TextStyle::new(tokens::TEXT_M.size, tokens::WEIGHT_MEDIUM);}";
    assert_rejects(&view(), "type-scale", &[source]);
    assert_accepts(&scale(), &[source]);
    assert_accepts(
        &view(),
        &[
            "fn view(){let s = tokens::TEXT_M.style(tokens::WEIGHT_MEDIUM);}",
            "fn style(text: &TextStyle) {}",
        ],
    );
}

#[test]
fn the_theme_rules_cover_only_the_app() {
    for path in [core("lib.rs"), app_test("theme.rs")] {
        assert_allows(&path, "themed-numbers", &["const SHEEN: f32 = 0.2;"]);
        assert_allows(&path, "palette-colors", &["fn c() { Color::BLACK; }"]);
    }
}
