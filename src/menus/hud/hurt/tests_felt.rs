//! Tests of the arcs over time: an arc fades out and frees its slot, heavier blows show stronger,
//! guarded ones dim and white, and near blows merge.

use super::felt::Felt;
use super::rig::{FULL, run};
use super::tune::{LIFE, PEAK, RADIUS, SLOTS};
use crate::combat::Weight;
use crate::ui::theme;

/// Heavier blows draw wider arcs.
const _: () = assert!(RADIUS[0] < RADIUS[1] && RADIUS[1] < RADIUS[2]);

/// Returns the opacity of the arc in `slot`, or 0 where it is free.
fn alpha(felt: &Felt, slot: usize) -> f32 {
    felt.marks[slot].map_or(0.0, |mark| mark.alpha())
}

/// An arc holds, fades and frees its slot after [`LIFE`] seconds, and the layer goes idle.
#[test]
fn an_arc_fades_out_and_frees_its_slot() {
    let mut felt = Felt::default();
    felt.mark(0.0, Weight::Heavy, false);
    run(&mut felt, 0.1, 1.0, FULL);
    let whole = alpha(&felt, 0);
    assert_eq!(whole, PEAK[Weight::Heavy as usize]);
    run(&mut felt, 0.5, 1.0, FULL);
    let fading = alpha(&felt, 0);
    assert!(fading > 0.0 && fading < whole, "{fading} after 0.6 s");
    run(&mut felt, LIFE, 1.0, FULL);
    assert!(felt.marks.iter().all(Option::is_none));
    assert!(!felt.busy());
}

/// A heavier blow shows a stronger and larger arc.
#[test]
fn heavier_blows_show_stronger() {
    let weights = [Weight::Light, Weight::Heavy, Weight::Crushing];
    let strength: Vec<f32> = weights
        .iter()
        .map(|weight| {
            let mut felt = Felt::default();
            felt.mark(0.0, *weight, false);
            alpha(&felt, 0)
        })
        .collect();
    assert!(strength[0] < strength[1] && strength[1] < strength[2]);
}

/// A blocked or parried blow shows white at half the opacity of the same blow taken in red.
#[test]
fn guarded_blows_show_white_and_dim() {
    let mut felt = Felt::default();
    felt.mark(0.0, Weight::Heavy, true);
    felt.mark(std::f32::consts::PI, Weight::Heavy, false);
    let guarded = felt.marks[0].unwrap();
    let taken = felt.marks[1].unwrap();
    assert_eq!(guarded.colour(), theme::TEXT);
    assert_eq!(taken.colour(), theme::DANGER);
    assert!((guarded.alpha() * 2.0 - taken.alpha()).abs() < 1e-6);
}

/// Blows from apart show apart, a blow near a showing arc refreshes it at the heavier weight, and
/// one more than the slots takes the place of the oldest.
#[test]
fn several_arcs_show_and_near_blows_merge() {
    let mut felt = Felt::default();
    felt.mark(0.0, Weight::Crushing, false);
    felt.mark(1.0, Weight::Light, false);
    felt.mark(2.0, Weight::Light, false);
    assert_eq!(felt.marks.iter().flatten().count(), 3);
    run(&mut felt, 0.3, 1.0, FULL);
    felt.mark(0.1, Weight::Light, false);
    assert_eq!(felt.marks.iter().flatten().count(), 3);
    let merged = felt.marks[0].unwrap();
    assert_eq!((merged.weight, merged.age), (Weight::Crushing, 0.0));
    for at in 0..SLOTS {
        felt.mark(3.0 + at as f32 * 0.5, Weight::Light, false);
    }
    assert_eq!(felt.marks.iter().flatten().count(), SLOTS);
    assert!(felt.marks.iter().flatten().all(|mark| mark.bearing != 1.0));
}
