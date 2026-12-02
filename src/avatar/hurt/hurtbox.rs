//! Hurtboxes: the robot as a blow meets it. Each plate of the drawn body is a capsule on its
//! segment, placed by the pose the body is drawn in, so a blow lands where the arms, the legs and
//! the head are this frame and passes where they are not.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::super::Avatar;
use super::super::animate::Anim;
use super::super::own::Own;
use super::super::rig::globals;
use super::plates::{ALL, PLATES};
use crate::combat::Capsule;
use crate::player::Player;

/// Returns the hurtboxes of a body placed at `root` in render space and drawn in `anim`.
pub fn hurtboxes(root: &Transform, anim: &Anim) -> [Capsule; PLATES] {
    let joints = globals(&anim.pose);
    ALL.map(|plate| {
        let placed = GlobalTransform::from(*root * joints[plate.seg as usize]);
        Capsule::boxed(&placed, plate.centre, plate.half)
    })
}

/// What the hurtboxes of the local robot are read from: the player, which this frame moved, and
/// the body under it with its pose.
#[derive(SystemParam)]
pub struct Hurtboxes<'w, 's> {
    /// The player and the body of this machine.
    own: Own<'w, 's>,
    /// Where each player stands.
    players: Query<'w, 's, &'static Transform, With<Player>>,
    /// Each body, placed under its player, and its pose.
    bodies: Query<'w, 's, (&'static Transform, &'static Anim), With<Avatar>>,
}

impl Hurtboxes<'_, '_> {
    /// Returns the hurtboxes of the local robot in render space, once it has a body.
    pub fn local(&self) -> Option<[Capsule; PLATES]> {
        let (player, body) = self.own.body()?;
        let at = self.players.get(player).ok()?;
        let (placed, anim) = self.bodies.get(body).ok()?;
        Some(hurtboxes(&at.mul_transform(*placed), anim))
    }
}
