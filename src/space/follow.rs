//! What the camera follows, in render space: the robot or the ship. The view rig reads it, and the
//! effects near the robot read where it stands, so it lives in the base layer under both.

use bevy::prelude::*;

/// What the camera follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Kind {
    /// The body walking, standing or swimming.
    #[default]
    OnFoot,
    /// The body gliding in the wingsuit or flying on its boosters.
    Flying,
    /// The ship, with the player seated in it.
    Ship,
}

/// The thing the camera follows, in render space. The game writes it every frame before the rig runs.
///
/// The rig keeps its state relative to this, so `up` and `forward` must turn with the world:
/// a rebase that moves and turns everything leaves the view as it was.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Target {
    /// Centre of the body capsule, or of the hull of the ship.
    pub position: Vec3,
    /// On foot and flying: the local up. For the ship: the direction of its roof.
    pub up: Vec3,
    /// The direction yaw is measured from. On foot and flying it must not turn with the yaw of
    /// the rig: use the north of the upright frame. For the ship: the direction of its nose.
    pub forward: Vec3,
    /// Velocity relative to the surroundings, in render axes. During a warp, the warp speed.
    pub velocity: Vec3,
    /// Angular velocity in render axes, radians per second. Only the ship needs it.
    pub spin: Vec3,
    /// The local up scaled by how near a surface is: zero in open space, unit length low in an
    /// atmosphere. Only the ship needs it.
    pub ground: Vec3,
    /// Radius of the sphere that holds the whole target.
    pub radius: f32,
    /// What the target is.
    pub kind: Kind,
    /// Roll of a flying body around its direction of flight, positive to the right.
    pub bank: f32,
    /// Direction the back of a flying body faces, in the upright axes of the target, or zero.
    /// When given, the camera rolls its roof toward it as seen along where it looks, a full turn
    /// round, in place of [`Self::bank`].
    pub back: Vec3,
    /// Where the eyes sit in a ship from the eyes of its pilot, in the axes of the hull, in
    /// metres: zero in the pilot seat, the way to the passenger seat in that seat.
    pub seat: Vec3,
    /// Where the neck of a body sits from its place standing upright, in the upright axes of
    /// the target, in metres: ahead and lower while it swims lying along its way. The eyes of a
    /// first person view sit on it. Zero for the ship.
    pub neck: Vec3,
}

impl Default for Target {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            up: Vec3::Y,
            forward: Vec3::NEG_Z,
            velocity: Vec3::ZERO,
            spin: Vec3::ZERO,
            ground: Vec3::ZERO,
            radius: 0.9,
            kind: Kind::OnFoot,
            bank: 0.0,
            back: Vec3::ZERO,
            seat: Vec3::ZERO,
            neck: Vec3::ZERO,
        }
    }
}
