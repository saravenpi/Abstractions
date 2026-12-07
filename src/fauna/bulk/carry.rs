//! The animals as decks: every body of an animal near the robot, a part of a giant or the capsule of
//! a smaller one, is given the pose it is drawn at this frame, in the anchor frame, so that the robot
//! that stands on it is carried by its motion, turn and sway included, see `player::ride`. While the
//! player is on foot its collider is moved there at once, so the robot never probes where the
//! animal stood a physics step ago.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::Shape;
use super::parts::PartBulk;
use crate::space::{Anchor, Deck, Location, Placed, on_foot, seat};

/// The bodies of the animals near the robot: their animal, their place on it, their deck and their
/// collider pose.
type Bodies<'w, 's> = Query<
    'w,
    's,
    (
        &'static ChildOf,
        &'static Transform,
        &'static mut Deck,
        Option<&'static mut Position>,
        Option<&'static mut Rotation>,
    ),
    Or<(With<PartBulk>, With<Shape>)>,
>;

/// Returns the pose in the anchor frame of a body placed at `place` on an animal whose root stands
/// at `root`.
pub fn pose(root: &Placed, place: &Transform) -> Placed {
    Placed {
        pos: root.pos + root.rot * place.translation.as_dvec3(),
        rot: (root.rot * place.rotation.as_dquat()).normalize(),
    }
}

/// Reads the motion of the body of every animal near the robot from the pose it is drawn at, and
/// while the player is on foot moves its collider there.
pub fn carry(
    time: Res<Time>,
    (anchor, location): (Res<Anchor>, Option<Res<Location>>),
    roots: Query<&Placed>,
    mut bodies: Bodies,
) {
    let dt = time.delta_secs_f64();
    let afoot = on_foot(location);
    for (animal, place, mut deck, position, rotation) in &mut bodies {
        let Ok(root) = roots.get(animal.parent()) else {
            continue;
        };
        let placed = pose(root, place);
        deck.advance(anchor.frame, placed, dt);
        if afoot {
            seat(&anchor, placed, (position, rotation));
        }
    }
}
