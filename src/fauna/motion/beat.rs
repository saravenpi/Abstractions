//! The clocks a body plan runs on its own: the cycle of a flap, a pulse, a body wave or a hop, the
//! roll of a roller, the angle of the wings and the squash of a soft part.

use bevy::math::Vec3;

use crate::universe::hash::{Rng, child};

/// Salt of the seeded phase of the plan's cycle of an individual.
const CYCLE_KEY: u64 = 0xC1C1;

/// The clocks a body plan runs on its own and what they show.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beat {
    /// Phase of the plan's cycle in turns: flap, pulse, body wave or hop.
    pub cycle: f32,
    /// Radians a roller has turned forward about its axle, 0 to a whole turn.
    pub roll: f32,
    /// Angle of the wings in radians above the body plane.
    pub wing: f32,
    /// Scale of a squashing part, whose product stays 1.
    pub squash: Vec3,
    /// Seed of the individual as a share of a turn.
    pub seed: f32,
}

impl Beat {
    /// Returns the clocks of the individual of `seed`, at rest, its cycle at a seeded phase so that a
    /// flock, a bloom or a herd spawned together never beats in step.
    pub(super) fn new(seed: u64) -> Self {
        Self {
            cycle: Rng::new(child(seed, CYCLE_KEY)).unit() as f32,
            roll: 0.0,
            wing: 0.0,
            squash: Vec3::ONE,
            seed: (seed % 997) as f32 / 997.0,
        }
    }
}
