//! The robot as an animal that fights it sees it.

use bevy::math::{DVec3, Vec3Swizzles};
use bevy::prelude::*;

use crate::fauna::beast::Beast;
use crate::space::Anchor;

/// The robot an animal fights: its place in the frame of the animal and in render space.
#[derive(Clone, Copy)]
pub struct Foe {
    /// Its place in the frame of the animal.
    pub local: Vec3,
    /// Its place in render space.
    pub render: Vec3,
    /// Its local up in render space.
    pub up: Vec3,
    /// The unit way it faces in render space.
    pub look: Vec3,
    /// The unit way from the animal to it along the ground, in render space: the way its blows push.
    pub away: Vec3,
}

/// Returns how far a robot whose middle is at `local` in the frame of `beast` lies in its horizontal
/// plane, and the unit way the animal faces.
pub fn shape(beast: &Beast, local: Vec3) -> (Vec2, Vec2) {
    let facing = (beast.motion.root.turn * Vec3::NEG_Z).xz();
    (
        (local - beast.motion.root.at).xz(),
        facing.normalize_or_zero(),
    )
}

/// Returns the robot at `robot`, whose place in the frame of the anchor is `here`, as the animal `beast`
/// sees it.
pub fn foe_of(anchor: &Anchor, beast: &Beast, (robot, here): (&Transform, DVec3)) -> Foe {
    let local = beast.spot.local(here);
    let flat = (local - beast.motion.root.at)
        .with_y(0.0)
        .normalize_or_zero();
    Foe {
        local,
        render: robot.translation,
        up: robot.up().as_vec3(),
        look: robot.forward().as_vec3(),
        away: anchor.rotation_to_render(beast.spot.rot) * flat,
    }
}
