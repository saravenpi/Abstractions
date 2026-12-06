//! Riding a hull: a body that stands on the deck of a ship, its own or a friend's, or on the back of
//! a giant animal, moves with it.
//!
//! While it rides, the body is put back each step where it stood on the hull, wherever the hull
//! went and however it turned, and its velocity is counted against the deck: it walks on it as
//! on the ground. What holds it there is the friction of its soles, see [`rule`]: a hull that
//! speeds up or turns harder than they hold, or flies faster through the air than they hold
//! against, slides it along the deck and off it. A body that leaves the hull, by a jump past
//! its edge, a step off a wing or the wind, takes the velocity of the hull with it.

pub mod rule;
mod step;
#[cfg(test)]
mod tests_rule;
pub mod tune;

pub(super) use step::{Rider, steer};

use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::controller::Motion;
use super::upright::{facing, yaw_toward};
use crate::space::{Anchor, Deck, up};

/// Where a body stands on the hull it rides.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Hold {
    /// The hull.
    deck: Entity,
    /// Position of the body centre in the axes of the hull, in metres from its origin.
    spot: DVec3,
    /// The orientation the hull had in the anchor frame when the body last stepped.
    turn: DQuat,
    /// Velocity of the hull under the body at its last step, in its upright frame.
    carried: Vec3,
}

/// The hull a body rides, if any. Every [`super::Player`] has one.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct Ride {
    /// Where the body stands on its hull.
    hold: Option<Hold>,
    /// What the hull moves the body by on this step besides its own velocity, taken off that
    /// velocity, in its upright frame: the velocity of a hull it left on this step, which already
    /// carried it at the start of the step, less the velocity of a hull it boarded on this step,
    /// which did not.
    shed: Vec3,
}

impl Ride {
    /// Returns the hull the body rides.
    pub fn deck(&self) -> Option<Entity> {
        self.hold.map(|hold| hold.deck)
    }

    /// Takes the body off its hull with the velocity `carried` the hull had under it.
    fn off(&mut self, carried: Vec3) {
        (self.hold, self.shed) = (None, self.shed + carried);
    }

    /// Returns the part of the velocity of the body that a hull already moved it by on this
    /// step, less the velocity of a hull it boarded on this step, and forgets it: zero unless it
    /// left or boarded a hull on this step.
    pub(super) fn shed(&mut self) -> Vec3 {
        std::mem::take(&mut self.shed)
    }
}

/// The hulls a body can ride, and the casts that find one under it.
#[derive(SystemParam)]
pub(super) struct Decks<'w, 's> {
    /// The render anchor.
    anchor: Res<'w, Anchor>,
    /// Casts against the collider trees.
    query: SpatialQuery<'w, 's>,
    /// The body every collider belongs to.
    colliders: Query<'w, 's, &'static ColliderOf>,
    /// The pose and the motion of every hull: a ship, or the body of a giant.
    hulls: Query<'w, 's, &'static Deck>,
}

impl Decks<'_, '_> {
    /// Returns the hull the collider `collider` belongs to, if it is one that was given a pose.
    fn hull_of(&self, collider: Entity) -> Option<Entity> {
        let body = self.colliders.get(collider).ok()?.body;
        self.hulls.get(body).ok()?.pose().map(|_| body)
    }

    /// Returns where a body centred at render position `at` stands on the hull `deck`, which
    /// carries it at `carried`.
    fn hold(&self, deck: Entity, at: Vec3, carried: Vec3) -> Option<Hold> {
        let placed = self.hulls.get(deck).ok()?.pose()?;
        Some(Hold {
            deck,
            spot: placed.rot.inverse() * (self.anchor.to_frame(at) - placed.pos),
            turn: placed.rot,
            carried,
        })
    }

    /// Moves a body that rides a hull to where it stood on it, now that the hull moved, and
    /// turns its heading and its velocity against the deck by the turn of the hull around the
    /// local up. A body whose hull is gone keeps the velocity that hull had.
    pub(super) fn carry(
        &self,
        ride: &mut Ride,
        (transform, motion): (&mut Transform, &mut Motion),
    ) {
        let Some(hold) = ride.hold else {
            return;
        };
        let Some(placed) = self.hulls.get(hold.deck).ok().and_then(Deck::pose) else {
            motion.velocity += hold.carried;
            ride.hold = None;
            return;
        };
        let anchor = &*self.anchor;
        let ahead = facing(up(anchor, transform.translation), motion.yaw) * Vec3::NEG_Z;
        transform.translation = anchor.to_render(placed.pos + placed.rot * hold.spot);
        if placed.rot == hold.turn {
            return;
        }
        let turned =
            anchor.rotation * (placed.rot * hold.turn.inverse()) * anchor.rotation.inverse();
        let yaw = yaw_toward(turned.as_quat() * ahead, up(anchor, transform.translation));
        let turn = super::wrap(yaw - motion.yaw);
        motion.velocity = Quat::from_rotation_y(turn) * motion.velocity;
        motion.yaw += turn;
    }

    /// Remembers where on its hull a riding body ended its step, at render position `at`.
    pub(super) fn keep(&self, ride: &mut Ride, at: Vec3) {
        if let Some(hold) = ride.hold {
            ride.hold = self.hold(hold.deck, at, hold.carried);
        }
    }
}
