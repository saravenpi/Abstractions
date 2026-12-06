//! What the mass of a ship does to its flight: the engines push the same at any mass, so a
//! heavier ship gets less of the acceleration they give the bare hull, and the lift nozzles hold
//! up a bounded weight. A ship too heavy for the gravity where it stands cannot lift off.

use bevy::math::DVec3;

use super::body::Ship;
use super::tune::{LIFT_THRUST, SHIP_MASS};

impl Ship {
    /// Returns the share of the acceleration of the bare hull the engines give this ship, from 0
    /// to 1: the hull's mass over the ship's.
    pub fn share(&self) -> f64 {
        (f64::from(SHIP_MASS) / self.mass.max(1.0)).min(1.0)
    }

    /// Returns the largest acceleration in metres per second squared the lift nozzles give this
    /// ship: the most weight per kilogram they hold up.
    pub fn bears(&self) -> f64 {
        LIFT_THRUST / self.mass.max(1.0)
    }

    /// Returns true when the weight `pull`, an acceleration of gravity, is more than the lift
    /// nozzles hold up: the ship cannot leave the ground.
    pub fn pinned(&self, pull: DVec3) -> bool {
        pull.length() > self.bears()
    }

    /// Returns `engines`, the acceleration the assist asks of the engines under the weight
    /// `pull`, as the engines give it: as asked while the lift nozzles bear the weight, else no
    /// more than they give, so a ship too heavy for the gravity sinks whatever is asked.
    pub fn bound(&self, engines: DVec3, pull: DVec3) -> DVec3 {
        match self.pinned(pull) {
            true => engines.clamp_length_max(self.bears()),
            false => engines,
        }
    }
}

/// Returns how many kilograms a ship of `mass` kilograms carries over what its lift nozzles hold
/// up under `gravity` metres per second squared, zero when it lifts off.
pub fn over(mass: f64, gravity: f64) -> f64 {
    match gravity > 0.0 {
        true => (mass - LIFT_THRUST / gravity).max(0.0),
        false => 0.0,
    }
}

/// Returns the lift-off margin of a ship of `mass` kilograms under `gravity` metres per second
/// squared: the push of its lift nozzles over its weight. Over 1 it lifts off, under 1 it stays.
pub fn margin(mass: f64, gravity: f64) -> f64 {
    LIFT_THRUST / (mass.max(1.0) * gravity.max(1e-9))
}
