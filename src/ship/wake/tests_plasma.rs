//! Tests of the wake of an entry: what the hot nose sheds leaves from its cap, along the flight and a
//! little slower than the ship, as glowing streaks and hot gas, never as a lit card.

use bevy::prelude::*;

use super::plasma::{EMBER, GAS, shed, start};
use crate::effects::Look;

/// An ember leaves from the cap of the nose, flies on along the flight a little slower than the ship
/// and glows as a spark; a puff is hot gas, larger, slower still and thinner where the shock is weak.
#[test]
fn the_nose_sheds_embers_and_hot_gas_along_its_flight() {
    let velocity = Vec3::new(0.0, -300.0, -2000.0);
    let at = Vec3::new(5.0, 100.0, 0.0);
    let colour = start(Vec3::new(1.0, 0.5, 0.6));
    for serial in 0..32 {
        let ember = shed(serial, (at, velocity, Vec3::Y), (1.0, colour), EMBER);
        assert_eq!(ember.look, Look::Spark);
        assert!(ember.at.distance(at) < 4.5, "{}", ember.at);
        let along = ember.velocity.dot(velocity.normalize());
        assert!(along > 0.75 * velocity.length() && along < velocity.length());
        let puff = shed(serial, (at, velocity, Vec3::Y), (0.5, colour), GAS);
        assert_eq!(puff.look, Look::Hot);
        assert!(puff.radius > ember.radius && puff.alpha < ember.alpha);
        assert!(puff.velocity.length() < ember.velocity.length());
        assert!(puff.ground.0.y < at.y - 1000.0);
    }
}

/// The wake starts half white, between white and the colour of the gas of the shock.
#[test]
fn the_wake_starts_half_white() {
    let half = Vec3::from_array(start(Vec3::new(1.0, 0.4, 0.2)));
    assert!(half.distance(Vec3::new(1.0, 0.7, 0.6)) < 1e-5, "{half}");
}
