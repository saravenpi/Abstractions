//! Tests of the small cues: a tick for a gain of the pack and not more than one each tenth of a
//! second, and a dry click only for an empty gun at rest.

use super::cues::{dry, due, gained};

/// A pack that grew ticks, one that shrank, stayed or is seen for the first time does not, and
/// ticks closer than the limit are dropped: the magnet draws many heaps in one frame.
#[test]
fn a_gain_ticks_once_per_tenth_of_a_second() {
    assert!(gained(Some(1.0), 1.4));
    assert!(!gained(Some(1.0), 1.0) && !gained(Some(1.0), 0.6) && !gained(None, 5.0));
    let mut last = 0.0;
    let heard: Vec<bool> = [1.0, 1.02, 1.09, 1.1, 1.15, 1.25]
        .into_iter()
        .map(|now| due(&mut last, now, 0.1))
        .collect();
    assert_eq!(heard, [true, false, false, true, false, true]);
}

/// The trigger clicks dry on a held gun with no round, and not on a loaded gun, during a reload
/// or with no gun in the hand.
#[test]
fn an_empty_gun_clicks_dry() {
    assert!(dry(Some(0), 0.0));
    assert!(!dry(Some(2), 0.0) && !dry(Some(0), 0.8) && !dry(None, 0.0));
}
