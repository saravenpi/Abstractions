//! Tests of the floor of dug ground: in a hole it is the bottom of the hole, beside it the ground the
//! region started from, read from the air over it or from the ground under it, and nothing out of
//! reach.

use bevy::math::DVec3;

use super::floor::floor_at;
use super::rig::{dug, globe};
use crate::world::digs::Digs;

/// Cells looked up and down for a floor in these tests.
const REACH: (i32, i32) = (5, 24);

/// Over the middle of the hole of the rig, a ball of six cells whose centre lies two cells under the
/// ground, the floor is the bottom of the ball, eight cells under the ground the region started from.
#[test]
fn the_floor_of_a_hole_is_its_bottom() {
    let globe = globe();
    let (_, live) = dug(&globe, &Digs::default());
    let ground = f64::from(live.base.floor(64.0, 64.0));
    let over = DVec3::new(64.0, ground + 1.0, 64.0);
    let floor = floor_at(&live, over, REACH).expect("the hole has a floor");
    assert!(
        (floor - (ground.round() - 8.0)).abs() < 0.75,
        "{floor} under {ground}"
    );
}

/// Twenty metres from the hole the floor is the ground the region started from, whether it is looked
/// for from the air over it or from just under it, and a point far under or over it finds none.
#[test]
fn the_floor_beside_a_hole_is_the_ground() {
    let globe = globe();
    let (_, live) = dug(&globe, &Digs::default());
    let ground = f64::from(live.base.floor(24.3, 24.6));
    for from in [3.0, 0.4, -2.0] {
        let at = DVec3::new(24.3, ground + from, 24.6);
        let floor = floor_at(&live, at, REACH).expect("the ground is in reach");
        assert!(
            (floor - ground).abs() < 0.1,
            "{floor} from {from}, not {ground}"
        );
    }
    let deep = DVec3::new(24.3, ground - 20.0, 24.6);
    assert_eq!(floor_at(&live, deep, REACH), None);
    let high = DVec3::new(24.3, ground + 40.0, 24.6);
    assert_eq!(floor_at(&live, high, REACH), None);
}
