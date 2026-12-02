//! Tests of the edges over time: the red edge of a blow comes at most twice a second and never
//! with the flashes reduced, the low-health edge comes under its threshold and clears when
//! mended, nothing shows with the indicators off, and the crack of a broken shield fades.

use super::felt::Felt;
use super::manner::Manner;
use super::rig::{CALM, FRAME, FULL, run};
use super::tune::{CRACK_LIFE, LOW, VEIL_GAP};
use crate::combat::Weight;

/// A heavy blow that took integrity reddens the edge; a light one, one that took nothing and any
/// with the flashes reduced do not.
#[test]
fn reduced_flashes_remove_the_full_screen_pulse() {
    let mut felt = Felt::default();
    felt.pulse(0.05, Weight::Light, FULL);
    felt.pulse(0.0, Weight::Crushing, FULL);
    felt.pulse(0.05, Weight::Crushing, CALM);
    assert_eq!(felt.edge(FULL), 0.0);
    felt.mark(0.0, Weight::Crushing, false);
    assert!(
        felt.marks[0].is_some(),
        "the arc stays with the flashes reduced"
    );
    felt.pulse(0.05, Weight::Crushing, FULL);
    assert!(felt.edge(FULL) > 0.0);
}

/// A blow every frame reddens the edge at most once per [`VEIL_GAP`]: two a second.
#[test]
fn red_edges_come_at_most_twice_a_second() {
    let mut felt = Felt::default();
    let mut starts = Vec::new();
    for frame in 0..(3.0 / FRAME) as usize {
        felt.pulse(0.05, Weight::Heavy, FULL);
        if felt.since == 0.0 {
            starts.push(frame as f32 * FRAME);
        }
        felt.step(FRAME, 1.0, FULL);
    }
    assert!(starts.len() >= 3 && starts.len() <= 6, "{starts:?}");
    assert!(
        starts
            .windows(2)
            .all(|pair| pair[1] - pair[0] >= VEIL_GAP - 1e-3)
    );
}

/// Under [`LOW`] the edge comes and breathes; with reduced flashes it holds still; mended, it
/// clears and the layer goes idle.
#[test]
fn the_low_health_edge_shows_under_its_threshold_and_clears() {
    let mut felt = Felt::default();
    run(&mut felt, 1.0, LOW + 0.05, FULL);
    assert_eq!(felt.edge(FULL), 0.0);
    run(&mut felt, 1.0, LOW - 0.1, FULL);
    let seen: Vec<f32> = (0..16)
        .map(|_| {
            run(&mut felt, 0.1, LOW - 0.1, FULL);
            felt.edge(FULL)
        })
        .collect();
    assert!(seen.iter().all(|alpha| *alpha > 0.0 && *alpha < 0.3));
    let (low, high) = seen
        .iter()
        .fold((1.0f32, 0.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
    assert!(high - low > 0.02, "the edge does not breathe");
    let still: Vec<f32> = (0..16)
        .map(|_| {
            run(&mut felt, 0.1, LOW - 0.1, CALM);
            felt.edge(CALM)
        })
        .collect();
    assert!(
        still
            .windows(2)
            .all(|pair| (pair[0] - pair[1]).abs() < 1e-6)
    );
    run(&mut felt, 1.0, 1.0, FULL);
    assert_eq!(felt.edge(FULL), 0.0);
    assert!(!felt.busy());
}

/// With the indicators off nothing shows: no edge, no crack, no low-health edge.
#[test]
fn off_shows_nothing() {
    let off = Manner {
        strength: 0.0,
        ..FULL
    };
    let mut felt = Felt::default();
    felt.pulse(0.05, Weight::Crushing, off);
    felt.crack();
    run(&mut felt, 1.0, 0.05, off);
    assert_eq!(
        (felt.edge(off), felt.cracked(off), felt.low),
        (0.0, 0.0, 0.0)
    );
}

/// The crack of a broken shield shows at once, dimmer with reduced flashes, and is gone after
/// [`CRACK_LIFE`] seconds.
#[test]
fn the_crack_of_a_broken_shield_fades() {
    let mut felt = Felt::default();
    felt.crack();
    assert!(felt.cracked(CALM) > 0.0 && felt.cracked(CALM) < felt.cracked(FULL));
    run(&mut felt, CRACK_LIFE + FRAME, 1.0, FULL);
    assert_eq!(felt.cracked(FULL), 0.0);
}
