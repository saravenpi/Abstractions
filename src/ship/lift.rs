//! What the mass of a ship does to its flight: the engines push the same at any mass, so a
//! heavier ship gets less of the acceleration they were tuned for, and the weight they can hold
//! up is bounded. A ship too heavy for the gravity where it stands cannot lift off.

use bevy::math::DVec3;

use super::body::Ship;
use super::tune::{SHIP_MASS, THRUST};

impl Ship {
    /// Returns the share of the acceleration of the bare hull the engines give this ship, from 0
    /// to 1: the hull's mass over the ship's.
    pub fn share(&self) -> f64 {
        (f64::from(SHIP_MASS) / self.mass.max(1.0)).min(1.0)
    }

    /// Returns the largest acceleration in metres per second squared every engine together gives
    /// this ship: the most weight per kilogram it can hold up.
    pub fn bears(&self) -> f64 {
        THRUST / self.mass.max(1.0)
    }

    /// Returns true when the weight `pull`, an acceleration of gravity, is more than every engine
    /// together holds up: the ship cannot leave the ground.
    pub fn pinned(&self, pull: DVec3) -> bool {
        pull.length() > self.bears()
    }

    /// Returns `engines`, the acceleration the assist asks of the engines under the weight
    /// `pull`, as the engines give it: as asked while they bear the weight, else no more than
    /// every engine together gives, so a ship too heavy for the gravity sinks whatever is asked.
    pub fn bound(&self, engines: DVec3, pull: DVec3) -> DVec3 {
        match self.pinned(pull) {
            true => engines.clamp_length_max(self.bears()),
            false => engines,
        }
    }
}

/// Returns how many kilograms a ship of `mass` kilograms carries over what its engines lift
/// under `gravity` metres per second squared, zero when it lifts off.
pub fn over(mass: f64, gravity: f64) -> f64 {
    match gravity > 0.0 {
        true => (mass - THRUST / gravity).max(0.0),
        false => 0.0,
    }
}
