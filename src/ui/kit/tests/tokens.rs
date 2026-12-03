//! The tokens, held on every component of the kit: every colour is a token of the theme, the
//! kit prints three sizes of text at most, and the keyboard reaches every control.

use bevy::input_focus::tab_navigation::TabIndex;
use bevy::prelude::*;
use bevy::text::FontSize;

use super::all::everything;
use super::app;
use crate::ui::theme;

/// The fills and the text colours the kit may show: tokens of the theme.
fn tokens() -> Vec<Color> {
    [
        [Color::NONE, theme::TEXT, theme::TEXT_2, theme::TEXT_OFF],
        [theme::INK, theme::INK_2, theme::ACCENT, theme::PRIMARY],
        [
            theme::GLASS,
            theme::GLASS_RAISED,
            theme::HOVER,
            theme::FOCUS,
        ],
        [theme::SELECT, theme::PRESSED, theme::HAIRLINE, theme::SCRIM],
        [theme::WARN, theme::DANGER, theme::PANEL, theme::PANEL],
        [
            theme::KEYCAP,
            theme::KEYCAP_INK,
            theme::KEYCAP,
            theme::KEYCAP,
        ],
    ]
    .concat()
}

/// Every fill and every text colour of every component is a token of the theme.
#[test]
fn every_colour_is_a_token() {
    let mut app = app();
    let found = everything(&mut app);
    let tokens = tokens();
    let known = |colour: Color| {
        tokens
            .iter()
            .any(|token| token.to_srgba() == colour.to_srgba())
    };
    for entity in found {
        let world = app.world();
        let fill = world.get::<BackgroundColor>(entity).map(|fill| fill.0);
        let tone = world.get::<TextColor>(entity).map(|tone| tone.0);
        assert!(fill.is_none_or(known), "fill {fill:?}");
        assert!(tone.is_none_or(known), "text {tone:?}");
    }
}

/// The kit prints three sizes of text at most, each on the type scale, and draws its icons on
/// their 24 pixel grid.
#[test]
fn the_kit_prints_three_sizes() {
    let mut app = app();
    let found = everything(&mut app);
    let mut sizes: Vec<f32> = Vec::new();
    for entity in found {
        let font = app.world().get::<TextFont>(entity);
        if let Some(FontSize::Px(size)) = font.map(|font| font.font_size) {
            sizes.push(size);
        }
    }
    sizes.sort_by(f32::total_cmp);
    sizes.dedup();
    let scale = [
        theme::FONT_SMALL,
        theme::FONT_BODY,
        theme::ICON,
        theme::FONT_HEADING,
    ];
    assert!(sizes.iter().all(|size| scale.contains(size)), "{sizes:?}");
    assert!(sizes.contains(&theme::FONT_SMALL) && sizes.contains(&theme::FONT_BODY));
}

/// Every control the keyboard walks to is a focus stop, and a pointer button with a key is not.
#[test]
fn the_keyboard_reaches_every_control() {
    let mut app = app();
    let found = everything(&mut app);
    let world = app.world();
    let stops = found
        .iter()
        .filter(|entity| world.get::<TabIndex>(**entity).is_some())
        .count();
    assert_eq!(
        stops, 17,
        "5 buttons, 3 rows, 2 options, 2 tabs, 2 fields, 1 list row, 2 answers"
    );
}
