//! Where a robot wakes: on the round pad of the repair station inside the habitat, or beside it when
//! another robot stands there, looking into the room.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::base::Base;
use super::habitat::{BERTHS, DOOR};

/// Distance in metres along the floor within which another robot takes a berth: the width of two
/// bodies and a margin.
const TAKEN: f64 = 0.8;

impl Base {
    /// Returns the planet position of the point `at` of the floor of the habitat, right and back of its
    /// centre.
    pub fn floor(&self, at: Vec2) -> DVec3 {
        let local = Vec3::new(at.x, 0.0, at.y) - DOOR;
        self.door + self.turn() * local.as_dvec3()
    }

    /// Returns where a robot wakes: the feet on the floor of the first berth of the habitat that none of
    /// the robots at the planet positions `others` stands on, the middle of the pad of the repair station
    /// first, and the horizontal direction it looks, into the room. With every berth taken it is the pad.
    pub fn berth(&self, others: &[DVec3]) -> (DVec3, DVec3) {
        let apart = |a: DVec3, b: DVec3| (a - b - self.up * (a - b).dot(self.up)).length();
        let free = |at: &&(Vec2, Vec2)| others.iter().all(|o| apart(*o, self.floor(at.0)) > TAKEN);
        let (at, toward) = BERTHS.iter().find(free).unwrap_or(&BERTHS[0]);
        let look = (toward.as_dvec2() - at.as_dvec2()).normalize();
        (
            self.floor(*at),
            (self.turn() * DVec3::new(look.x, 0.0, look.y)).normalize(),
        )
    }
}
