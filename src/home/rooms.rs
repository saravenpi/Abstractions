//! Where a body is about the habitat: at its door, in its doorway, under its roof or in the cradle of
//! the repair station. Other modules ask the base, and the base answers from its door.

use bevy::math::{DQuat, DVec2, DVec3};
use bevy::prelude::*;

use super::base::Base;
use super::door::LEAF;
use super::habitat::{DOOR, DOORWAY, SIZE, THICK};
use super::tune::{BODY, DOORWAY_DEPTH, HABITAT, HABITAT_GROUND, REPAIR};
use crate::space::{Anchor, Frame};

/// Distance in metres above and below the middle of the door within which a body is on the floor of
/// the habitat.
const STOREY: f64 = 2.5;

/// What the repair station of the habitat does.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Bay {
    /// True while the station mends the robot that stands in its cradle.
    pub working: bool,
}

impl Base {
    /// Returns the rotation from the axes of the habitat (+x right of its door, +y up, +z out of its
    /// door) to planet axes.
    pub fn turn(&self) -> DQuat {
        self.rot() * DQuat::from_rotation_y(f64::from(HABITAT.yaw))
    }

    /// Returns where the planet position `pos` lies in the axes of the habitat, from the middle of
    /// its doorway: right of it, above it, and out of the door.
    fn off_door(&self, pos: DVec3) -> DVec3 {
        self.turn().inverse() * (pos - self.door)
    }

    /// Returns true when a body whose middle is at the planet position `pos` stands in the doorway:
    /// the door never shuts on it.
    pub fn in_doorway(&self, pos: DVec3) -> bool {
        let at = self.off_door(pos).abs();
        let half = f64::from(LEAF.x) * 0.5 + f64::from(BODY);
        at.x <= half && at.y <= f64::from(DOORWAY.y) && at.z <= DOORWAY_DEPTH
    }

    /// Returns true when the planet position `pos` is inside the habitat: between its outer walls,
    /// above the underside of its floor and under the top of its roof. Rain, snow and leaves stay out.
    pub fn indoors(&self, pos: DVec3) -> bool {
        let at = self.off_door(pos) + DOOR.as_dvec3();
        let half = SIZE.as_dvec3() * 0.5;
        let top = f64::from(SIZE.y + THICK.3);
        at.x.abs() <= half.x && at.z.abs() <= half.z && at.y >= -f64::from(THICK.2) && at.y <= top
    }

    /// Returns the disc of ground under the habitat, its porch and its longest ramp: its middle in planet
    /// axes, on the level of the base centre, and its radius in metres. No animal walks into it.
    pub fn grounds(&self) -> (DVec3, f64) {
        let (at, radius) = (HABITAT_GROUND.0.as_dvec2(), f64::from(HABITAT_GROUND.1));
        (self.centre + self.east * at.x - self.north * at.y, radius)
    }

    /// Returns true when the render position `at` is inside the habitat, read through `anchor`. False
    /// whenever the anchor is not the round surface of the planet of the base.
    pub fn shelters(&self, anchor: &Anchor, at: Vec3) -> bool {
        anchor.frame == Frame::Surface(self.body)
            && !anchor.flat
            && self.indoors(anchor.to_frame(at))
    }

    /// Returns true when a body at the planet position `pos` stands in the cradle of the repair
    /// station, on the floor of the repair bay.
    pub fn at_repair(&self, pos: DVec3) -> bool {
        let from = pos - self.centre;
        let apart = DVec2::new(from.dot(self.east), -from.dot(self.north)) - REPAIR.0.as_dvec2();
        apart.length() <= REPAIR.1 && (pos - self.door).dot(self.up).abs() <= STOREY
    }
}
