//! Tests of the range of rounds: full damage up to the range, a smooth fall to the floor at twice
//! it, and a stated range for every kind.

use super::range::falloff;
use super::tune::{FALLOFF_FAR, FALLOFF_FLOOR};
use super::{GunKind, KINDS};

/// A round keeps its full damage at the muzzle, under its range and at its range.
#[test]
fn full_damage_up_to_the_range() {
    for flown in [0.0, 10.0, 39.9, 40.0] {
        assert_eq!(falloff(flown, 40.0), 1.0, "{flown}");
    }
}

/// A round keeps only the floor share at the far end of the fall and past it.
#[test]
fn floor_at_and_past_the_far_end() {
    let far = 40.0 * FALLOFF_FAR;
    for flown in [far, far + 1.0, far * 10.0] {
        assert!(
            (falloff(flown, 40.0) - FALLOFF_FLOOR).abs() < 1e-5,
            "{flown}"
        );
    }
}

/// Damage never rises as a round flies further, and stays between the floor and full.
#[test]
fn falloff_is_monotone() {
    let mut last = 1.0;
    for step in 0..=200 {
        let share = falloff(step as f32, 40.0);
        assert!(share <= last + 1e-6, "{step}");
        assert!((FALLOFF_FLOOR - 1e-6..=1.0).contains(&share), "{step}");
        last = share;
    }
}

/// Every kind states a positive range, and the shotgun's spread gives it the shortest.
#[test]
fn every_kind_has_a_range_and_the_shotgun_the_shortest() {
    let shotgun = GunKind::Shotgun.stats().range;
    for kind in KINDS {
        let range = kind.stats().range;
        assert!(range > 0.0, "{kind:?}");
        assert!(kind == GunKind::Shotgun || range > shotgun, "{kind:?}");
    }
}
