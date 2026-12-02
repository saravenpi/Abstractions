//! The flinch of a body that was hit, drawn by the walk: the hips are pushed along the blow and spring
//! back. The torso and every part that hangs on it move by the same push, so no part slides out of its
//! socket, and the legs bend to the feet that stay planted. The telegraph of an attack is not drawn here:
//! the brace bends the joints of the part that strikes (see `crate::fauna::motion::brace`).

use bevy::prelude::*;

use super::Dead;
use super::tune::FLINCH;
use crate::fauna::Frozen;
use crate::fauna::beast::Beast;

/// A body that was hit: pushed by `push` in the frame of the animal, springing back over [`FLINCH`]
/// seconds.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Flinch {
    /// Where the blow pushed it at first, in metres.
    pub push: Vec3,
    /// Seconds since the blow.
    pub age: f32,
}

/// Sets the push of each living animal that flinches from a blow on its motion, springing back over
/// [`FLINCH`] seconds, and lets it go once it sprang back. The walk then draws the hips pushed: the body,
/// its neck and its tail move as one, and the legs reach from the moved hips to the feet that stay
/// planted. Moving every part, feet included, slid the planted feet along the ground and into it. A
/// dead body is posed no more, so its flinch is dropped at once.
pub fn gesture(
    mut commands: Commands,
    time: Res<Time>,
    mut beasts: Query<(Entity, &mut Beast, &mut Flinch, Has<Dead>), Without<Frozen>>,
) {
    for (entity, mut beast, mut flinch, dead) in &mut beasts {
        flinch.age += time.delta_secs();
        let left = (1.0 - flinch.age / FLINCH).max(0.0) * f32::from(u8::from(!dead));
        beast.motion.push = flinch.push * left;
        if dead || flinch.age >= FLINCH {
            commands.entity(entity).remove::<Flinch>();
        }
    }
}
