//! The collapse: a body that just died drops to the ground if it was off it, its legs buckle, it
//! sinks onto its belly and rolls onto its side, its neck, head and tail sag to the ground and its
//! limbs go limp (see [`crate::fauna::motion::dead`]). Its root already lies where the carcass rests
//! ([`super::rest`]); the collapse moves its parts in the frame of that root.

use bevy::prelude::*;

use crate::fauna::beast::{Beast, Part};
use crate::fauna::motion::{self, dead::Fall};
use crate::fauna::place::Spot;
use crate::space::Placed;

/// The fall of a body that just died. It is removed once the body lies still.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Slump {
    /// How its parts fall.
    pub fall: Fall,
    /// Seconds since it died.
    pub age: f32,
}

/// Moves `pose`, every part in the flat frame of `spot`, into the frame of the root laid at `placed`.
pub fn framed(spot: &Spot, placed: Placed, pose: &mut [motion::Placed]) {
    let origin = spot.local(placed.pos);
    let back = (spot.rot.inverse() * placed.rot).as_quat().inverse();
    for (at, rot, _) in pose.iter_mut() {
        *at = back * (*at - origin);
        *rot = back * *rot;
    }
}

/// Lets every body that died fall one frame: poses its parts as its fall has them now, and lets it lie
/// once it lies still.
pub fn slump(
    mut commands: Commands,
    time: Res<Time>,
    mut bodies: Query<(Entity, &Beast, &mut Slump)>,
    mut parts: Query<&mut Transform, With<Part>>,
    mut pose: Local<Vec<motion::Placed>>,
) {
    for (entity, beast, mut slump) in &mut bodies {
        slump.age += time.delta_secs();
        slump.fall.pose(slump.age, &mut pose);
        for (part, &(at, rot, scale)) in beast.parts.iter().zip(pose.iter()) {
            if let Some(mut t) = part.and_then(|p| parts.get_mut(p).ok()) {
                t.set_if_neq(Transform {
                    translation: at,
                    rotation: rot,
                    scale,
                });
            }
        }
        if slump.fall.done(slump.age) {
            commands.entity(entity).remove::<Slump>();
        }
    }
}
