//! Tests of how the distance labels of the compass keep their place from one frame to the next:
//! a label keeps its order and its state near the point where two of them meet.

use super::space::{HYSTERESIS, space_steady, wide};
use super::tests_space::{scene, space};
use crate::menus::MarkerKind;

/// Short distance labels clamp their collision box to at least five characters, and two marks of
/// the same rank whose distances cross by a few centimetres keep their order by index instead of
/// swapping front and back every frame.
#[test]
fn short_distances_and_nearly_equal_gaps_stay_steady() {
    assert_eq!(wide(8.0), wide(999.0));
    let (all, mut a) = scene(&[
        (MarkerKind::Waypoint, 200.0, 400.05),
        (MarkerKind::Waypoint, 200.0, 399.95),
    ]);
    let (_, mut b) = scene(&[
        (MarkerKind::Waypoint, 200.0, 399.95),
        (MarkerKind::Waypoint, 200.0, 400.05),
    ]);
    space(&mut a, &all);
    space(&mut b, &all);
    assert_eq!(a.last().unwrap().index, 0);
    assert_eq!(b.last().unwrap().index, 0);
}

/// A distance label crossing the overlap threshold keeps its prior state inside the
/// [`HYSTERESIS`] band so borderline motion does not flicker it on and off.
#[test]
fn distance_labels_keep_a_hysteresis_band_near_overlap() {
    let need = (wide(200.0) + wide(400.0)) * 0.5;
    let step = |offset: f32, was_said: &[usize]| {
        let (all, mut seen) = scene(&[
            (MarkerKind::Waypoint, 200.0, 200.0),
            (MarkerKind::Waypoint, 200.0 + need + offset, 400.0),
        ]);
        space_steady(&mut seen, &all, was_said);
        seen.iter().find(|mark| mark.index == 1).unwrap().said
    };
    let half = HYSTERESIS * 0.5;
    assert!(step(HYSTERESIS + 1.0, &[]));
    assert!(step(-half, &[0, 1]));
    assert!(!step(-HYSTERESIS - 1.0, &[0, 1]));
    assert!(!step(half, &[0]));
    assert!(step(HYSTERESIS + 1.0, &[0]));
}
