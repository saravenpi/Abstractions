//! Checks the colours of the year and of the wood: barks that read apart, and a red autumn on the deciduous.

use super::super::fixture::{garden, of};
use super::super::{Paint, Stage};
use super::{BARKS, autumn};

/// Returns the luminance of linear colour `c`.
fn luma(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// Sorted by value, each bark is at least 10 percent brighter than the one before, so its step survives the
/// banding of the screen.
#[test]
fn barks_step_in_value() {
    let values: Vec<f32> = BARKS.iter().map(|c| luma(*c)).collect();
    for pair in values.windows(2) {
        assert!(pair[1] >= 1.1 * pair[0], "{values:?}");
    }
}

/// The red of autumn is redder than its gold, which is redder than the green leaf it turned from.
#[test]
fn autumn_turns_gold_then_red() {
    let green = [0.05, 0.3, 0.04];
    let (gold, red) = autumn(green);
    let warmth = |c: [f32; 3]| c[0] / c[1].max(1e-4);
    assert!(warmth(gold) > warmth(green), "{gold:?}");
    assert!(warmth(red) > 2.0 * warmth(gold), "{red:?} against {gold:?}");
}

/// Only a deciduous group in autumn has a blush, and none is left out of autumn.
#[test]
fn blush_only_in_autumn() {
    let life = garden(9, &[0], vec![]);
    let autumn = of(&life, 0, Stage::Fruit);
    let Paint { blush, .. } = autumn.paint;
    assert_eq!(blush.is_some(), autumn.form.deciduous);
    for stage in [Stage::Ever, Stage::Bloom, Stage::Green, Stage::Dormant] {
        assert!(of(&life, 0, stage).paint.blush.is_none(), "{stage:?}");
    }
}
