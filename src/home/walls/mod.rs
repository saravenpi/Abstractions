//! The habitat as a solid shell, for what flies past it and for what is heard through it: whether a
//! point is inside it, where a short move first meets one of its walls, its floor or its roof, where
//! its door is and how far it is open, and the size of its hall. Read only: the effects stop their
//! particles with it and the audio hears the house with it.

mod cross;
#[cfg(test)]
mod tests;

use bevy::prelude::*;

use super::base::Base;
use super::door::{Door, travel};
use super::habitat::{DOOR, ROOMS, SIZE, THICK};
use crate::space::{Anchor, Frame};

use cross::OUTER;

/// Inner size in metres of the hall, the room the door opens into: wall to wall across, floor to
/// ceiling, and front wall to back wall.
pub const HALL: Vec3 = Vec3::new(ROOMS.1 - ROOMS.0 - THICK.1, SIZE.y, SIZE.z - 2.0 * THICK.0);

/// The habitat of the base in render space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Walls {
    /// The middle of its floor, in render space.
    pub origin: Vec3,
    /// The turn from the axes of the habitat (+x right of its door, +y up, +z out of its door) to
    /// render axes.
    pub turn: Quat,
    /// How far the leaf of the door has slid off the doorway, from 0 shut to 1 open.
    pub open: f32,
}

impl Base {
    /// Returns the habitat in the render space of `anchor`, with its door as `door` has it, shut
    /// without one. Nothing when the anchor is not the round surface of the planet of the base.
    pub fn walls(&self, anchor: &Anchor, door: Option<&Door>) -> Option<Walls> {
        if anchor.frame != Frame::Surface(self.body) || anchor.flat {
            return None;
        }
        let turn = self.turn();
        let origin = self.door - turn * DOOR.as_dvec3();
        Some(Walls {
            origin: anchor.to_render(origin),
            turn: anchor.rotation_to_render(turn),
            open: door.map_or(0.0, |door| travel(door.phase)),
        })
    }
}

impl Walls {
    /// Returns where the render position `at` lies in the axes of the habitat, from the middle of
    /// its floor.
    pub fn local(&self, at: Vec3) -> Vec3 {
        self.turn.inverse() * (at - self.origin)
    }

    /// Returns the render position of the point `local` of the habitat.
    fn render(&self, local: Vec3) -> Vec3 {
        self.origin + self.turn * local
    }

    /// Returns true when the render position `at` is inside the habitat: between its outer walls,
    /// above the underside of its floor and under the top of its roof, as [`Base::indoors`] says.
    pub fn inside(&self, at: Vec3) -> bool {
        OUTER.holds(self.local(at))
    }

    /// Returns the middle of the doorway and the unit way out of it, in render space.
    pub fn door(&self) -> (Vec3, Vec3) {
        (self.render(DOOR), self.turn * Vec3::Z)
    }

    /// Returns the middle of the floor and its unit up, in render space.
    pub fn floor(&self) -> (Vec3, Vec3) {
        (self.origin, self.turn * Vec3::Y)
    }

    /// Returns where a move from `from` to `to`, in render space, first meets the shell, and the unit
    /// normal of the face it meets, turned toward `from`: from outside the outer faces of the walls,
    /// the roof and the underside of the floor, from inside their inner faces, the ceiling and the
    /// floor. The part of the doorway the leaf has slid off lets it through. A move that starts in
    /// the thickness of a wall, or that never comes near the house, meets nothing.
    pub fn stop(&self, from: Vec3, to: Vec3) -> Option<(Vec3, Vec3)> {
        let (a, b) = (self.local(from), self.local(to));
        let (share, normal) = cross::meet(a, b, self.open)?;
        Some((self.render(a.lerp(b, share)), self.turn * normal))
    }
}
