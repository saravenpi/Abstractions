//! Tests of the gain of a star: it rises with the log of its light, it runs from the floor to the
//! ceiling across the span, and a brighter star is clearly brighter than a faint one.

use super::shine;
use super::tune::{GAIN_CEIL, GAIN_FLOOR, STAR_FAINT, STAR_SPAN};

/// The gain rises by the same step for each step of light: a star with half a decade more light
/// has half a decade's step more gain, the same at any light inside the span.
#[test]
fn the_gain_rises_with_the_log_of_the_light() {
    let per_decade = (GAIN_CEIL - GAIN_FLOOR) / STAR_SPAN;
    let step = shine(-3.0).1 - shine(-3.5).1;
    assert!((step - 0.5 * per_decade).abs() < 1e-4, "{step}");
    let later = shine(-2.0).1 - shine(-2.5).1;
    assert!((later - 0.5 * per_decade).abs() < 1e-4, "{later}");
}

/// The span runs from the floor to the ceiling: the faintest star of the span is at the floor and
/// the brightest at the ceiling.
#[test]
fn the_gain_runs_from_the_floor_to_the_ceiling_across_the_span() {
    assert!((shine(STAR_FAINT).1 - GAIN_FLOOR).abs() < 1e-5);
    assert!((shine(STAR_FAINT + STAR_SPAN).1 - GAIN_CEIL).abs() < 1e-5);
}

/// A star with two decades more light is clearly brighter: its gain is more than twice as high.
/// The old curve put both at the floor.
#[test]
fn a_bright_star_is_clearly_brighter_than_a_faint_one() {
    let (_, bright) = shine(-1.5);
    let (_, faint) = shine(-3.5);
    assert!(bright > 2.0 * faint, "{bright} against {faint}");
}

/// The gain never falls as the light grows, and it stays between the floor and the ceiling.
#[test]
fn the_gain_is_monotonic_and_bounded() {
    let gains: Vec<f32> = (-80..=30).map(|step| shine(step as f32 * 0.1).1).collect();
    assert!(gains.windows(2).all(|pair| pair[0] <= pair[1]), "{gains:?}");
    assert!(
        gains
            .iter()
            .all(|gain| (GAIN_FLOOR..=GAIN_CEIL).contains(gain))
    );
}
