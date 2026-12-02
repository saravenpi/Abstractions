//! Checks the triangles of plain and bent blades, and which bands hold blades that bend.

use super::{RUNGS, fine, indices};
use crate::world::blades::fade::ranks;
use crate::world::blades::tune::BANDS;

/// A plain blade is its own three corners; a bent one is five triangles that use its three corners and its
/// four rungs, and every corner of the mesh is used.
#[test]
fn a_bent_blade_is_a_strip_of_five_triangles() {
    let found = indices(9, &[3]);
    assert_eq!(&found[..3], &[0, 1, 2]);
    assert_eq!(&found[18..], &[6, 7, 8]);
    let strip = &found[3..18];
    assert_eq!(strip.len(), 15);
    for corner in [3, 4, 5, 9, 10, 11, 12] {
        assert!(strip.contains(&corner), "corner {corner} is not drawn");
    }
    assert!(strip.iter().all(|c| [3, 4, 5, 9, 10, 11, 12].contains(c)));
    assert_eq!(
        &strip[12..],
        &[11, 12, 5],
        "the last triangle ends at the tip"
    );
}

/// The rungs of the second bent blade come after those of the first.
#[test]
fn rungs_follow_the_order_of_their_blades() {
    let found = indices(6, &[0, 3]);
    assert_eq!(found.len(), 30);
    assert_eq!(found[..3], [0, 1, 7]);
    assert_eq!(found[15..18], [3, 4, 11]);
    assert_eq!(found.iter().max(), Some(&(6 + 2 * RUNGS.len() as u32 - 1)));
}

/// The rungs rise along the blade and stop short of its tip.
#[test]
fn the_rungs_stand_between_root_and_tip() {
    assert!(RUNGS[0][1] > 0.0 && RUNGS[0][1] < RUNGS[2][1] && RUNGS[2][1] < 1.0);
    assert_eq!((RUNGS[0][1], RUNGS[2][1]), (RUNGS[1][1], RUNGS[3][1]));
}

/// Every blade of a band bends or none does: the three bands seen from afar hold plain blades, the three built
/// within about 14 m of the camera bent ones.
#[test]
fn only_the_near_bands_bend() {
    for band in 0..BANDS.len() {
        let held = ranks(band);
        assert_eq!(fine(held.start), band >= 3, "band {band}");
        assert_eq!(fine(held.end - 1e-4), band >= 3, "band {band}");
    }
}
