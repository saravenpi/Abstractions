//! The body another player's robot has on this machine: the capsule of a standing robot on the
//! layer of the bodies, so the robot of this player, its ship and its companion meet it, while
//! blows, thrown tools and the camera pass it by and reach it by their own aim. It never pushes
//! anything: the robot of this player slides along it as along a wall.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::{BODY_LENGTH, BODY_RADIUS};
use crate::world::ANIMALS;

/// Returns the physics of the robot of another player, placed where its records put the middle of
/// its body. A seated robot takes `ColliderDisabled` beside it: its ship is the solid there.
pub fn puppet_body() -> impl Bundle {
    (
        RigidBody::Kinematic,
        Collider::capsule(BODY_RADIUS, BODY_LENGTH),
        CollisionLayers::new(ANIMALS, LayerMask::ALL),
    )
}
