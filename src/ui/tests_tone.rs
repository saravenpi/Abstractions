//! Tests of the tone ramp: no token has a blue hue, the surface steps are ordered, and text
//! keeps its contrast on glass, on every state of a control, on the white primary action and in
//! a keycap, over a pure white scene and over a black one.

use bevy::prelude::*;

use super::backdrop::contrast;
use super::color_rig::on_fill;
use super::glass_rig::{on_glass, stacked};
use super::theme;

/// The glass a row sits on: a card on a panel.
const CARD: [Color; 2] = [theme::GLASS, theme::GLASS_RAISED];

/// Returns the red, green and blue of the colour written on `line` of the token file, if it
/// writes one as numbers.
fn written(line: &str) -> Option<[f32; 3]> {
    let (_, values) = line.split_once("Color::srgb")?;
    let (_, values) = values.split_once('(')?;
    let mut channels = values
        .split([',', ')'])
        .map(|value| value.trim().parse::<f32>());
    Some([
        channels.next()?.ok()?,
        channels.next()?.ok()?,
        channels.next()?.ok()?,
    ])
}

/// No blue remains: every colour written in the token file is a grey, white or black, except
/// the warm meaning colours, where red leads and blue is the weakest channel. The file is read
/// as text, so a token added later is held to the rule too.
#[test]
fn no_token_is_blue() {
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/src/ui/theme/tone.rs");
    let text = std::fs::read_to_string(file).expect("the token file");
    let colours: Vec<[f32; 3]> = text.lines().filter_map(written).collect();
    assert!(colours.len() >= 24, "only {} colours read", colours.len());
    let mut warm = 0;
    for [red, green, blue] in colours {
        let grey = red == green && green == blue;
        let meaning = red >= green && green > blue;
        assert!(grey || meaning, "{red} {green} {blue}");
        warm += usize::from(!grey);
    }
    assert_eq!(warm, 3, "only PIN, WARN and DANGER carry a hue");
    for token in [theme::ACCENT, theme::SELECT, theme::FOCUS, theme::PRIMARY] {
        let token = token.to_srgba();
        assert_eq!((token.red, token.green, token.blue), (1.0, 1.0, 1.0));
    }
}

/// Each step of the surface ramp is a white fill stronger than the one before it: raised,
/// hover, focus, selected, pressed, then the primary action and its full white.
#[test]
fn the_surface_ramp_is_ordered() {
    let ramp = [
        theme::GLASS_RAISED,
        theme::HOVER,
        theme::FOCUS,
        theme::SELECT,
        theme::PRESSED,
        theme::PRIMARY,
        theme::ACCENT,
    ];
    for pair in ramp.windows(2) {
        assert!(pair[0].alpha() < pair[1].alpha(), "{pair:?}");
    }
    assert!(theme::SELECT.alpha() >= 2.0 * theme::HOVER.alpha());
    assert!(theme::FOCUS.alpha() >= 2.0 * theme::HOVER.alpha());
    assert!(theme::TEXT_2.alpha() > theme::TEXT_OFF.alpha());
    assert!(theme::INK.alpha() > theme::INK_2.alpha());
}

/// Both text tones keep 4.5 to 1 on a glass panel and on a card on it, over a pure white scene
/// and over a black one.
#[test]
fn text_reads_on_glass_over_a_white_and_a_black_scene() {
    for scene in [0.0, 1.0] {
        for text in [theme::TEXT, theme::TEXT_2] {
            let panel = on_glass(text, &[theme::GLASS], scene);
            let card = on_glass(text, &CARD, scene);
            assert!(panel >= 4.5, "{text:?} over {scene}: {panel}");
            assert!(card >= 4.5, "{text:?} over {scene}: {card}");
        }
    }
    assert!(on_glass(theme::TEXT, &CARD, 0.0) >= 10.0);
    assert!(on_glass(theme::TEXT_OFF, &CARD, 0.0) >= 4.5);
}

/// On a hovered, focused or selected control of a card, text keeps 4.5 to 1 over a black scene,
/// and 4 to 1 for the moment it is held down. Over a pure white scene, the worst case, every
/// state keeps 3 to 1.
#[test]
fn text_reads_on_every_state_of_a_control() {
    let states = [
        (theme::HOVER, 4.5),
        (theme::FOCUS, 4.5),
        (theme::SELECT, 4.5),
        (theme::PRESSED, 4.0),
    ];
    for (state, floor) in states {
        let fills = [theme::GLASS, theme::GLASS_RAISED, state];
        let dark = on_glass(theme::TEXT, &fills, 0.0);
        let bright = on_glass(theme::TEXT, &fills, 1.0);
        assert!(dark >= floor, "{state:?}: {dark} under {floor}");
        assert!(bright >= 3.0, "{state:?}: {bright}");
    }
}

/// The focused control shows on glass by its fill alone: it stands 2 to 1 from the panel around
/// it over a black scene and 1.5 to 1 over a pure white one, further than a hovered control,
/// and a selected one stands further still.
#[test]
fn the_focused_control_stands_out_from_the_glass() {
    for (scene, floor) in [(0.0, 2.0), (1.0, 1.5)] {
        let glass = stacked(&[theme::GLASS], scene);
        let apart = |state| contrast(stacked(&[theme::GLASS, state], scene), glass);
        let (hover, focus, select) = (
            apart(theme::HOVER),
            apart(theme::FOCUS),
            apart(theme::SELECT),
        );
        assert!(focus >= floor, "over {scene}: {focus}");
        assert!(hover < focus && focus < select, "over {scene}");
    }
}

/// Ink on the white fill of the primary action keeps 7 to 1 at rest and while it is the
/// current one, and the lighter ink of its key 4.5 to 1, mixed in linear light and in sRGB.
#[test]
fn ink_reads_on_the_primary_action() {
    for fill in [theme::PRIMARY, theme::ACCENT] {
        for scene in [0.0, 1.0] {
            let fills = [theme::GLASS, fill];
            let label = on_glass(theme::INK, &fills, scene);
            let key = on_glass(theme::INK_2, &fills, scene);
            assert!(label >= 7.0, "{fill:?} over {scene}: {label}");
            assert!(key >= 4.5, "{fill:?} over {scene}: {key}");
            assert!(on_fill(theme::INK, fill, scene) >= 7.0, "{fill:?}");
            assert!(on_fill(theme::INK_2, fill, scene) >= 4.5, "{fill:?}");
        }
    }
}

/// The name of a key reads in its keycap wherever the keycap stands: ink on the light cap keeps
/// 7 to 1 on glass, on the selection and over the bare HUD, and white on the dark cap keeps 4.5
/// to 1 on the white fill of the primary action, over a pure white scene and a black one.
#[test]
fn a_key_reads_in_its_keycap() {
    for scene in [0.0, 1.0] {
        for under in [
            &[][..],
            &[theme::GLASS][..],
            &[theme::GLASS, theme::SELECT][..],
        ] {
            let fills: Vec<Color> = under.iter().copied().chain([theme::KEYCAP]).collect();
            let light = on_glass(theme::INK, &fills, scene);
            assert!(light >= 7.0, "{under:?} over {scene}: {light}");
        }
        for fill in [theme::PRIMARY, theme::ACCENT] {
            let fills = [theme::GLASS, fill, theme::KEYCAP_INK];
            let dark = on_glass(theme::TEXT, &fills, scene);
            assert!(dark >= 4.5, "{fill:?} over {scene}: {dark}");
        }
        assert!(on_fill(theme::INK, theme::KEYCAP, scene) >= 7.0);
    }
}
