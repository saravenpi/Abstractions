//! The flinch of a body that was hit, drawn over the walk: the whole body is pushed along the blow and
//! springs back. Every part moves by the same push, so no part slides out of its socket and nothing
//! that hangs on the part hit is left behind in the air. The telegraph of an attack is not drawn here:
//! the brace bends the joints of the part that strikes (see `crate::fauna::motion::brace`).

use bevy::prelude::*;

use super::Dead;
use super::tune::FLINCH;
use crate::fauna::Frozen;
use crate::fauna::beast::{Beast, Part};

/// A body that was hit: pushed by `push` in the frame of the animal, springing back over [`FLINCH`]
/// seconds.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Flinch {
    /// Where the blow pushed it at first, in metres.
    pub push: Vec3,
    /// Seconds since the blow.
    pub age: f32,
}

/// The drawn parts, which a flinch moves.
type Limbs<'w, 's> = Query<'w, 's, &'static mut Transform, With<Part>>;

/// Moves every part of each living animal that flinches from a blow, all by the same push, and lets
/// it go once it sprang back. Pushing only the part hit pulled it out of its socket, up to a quarter
/// of the body away, and left its eyes, horns or shin where they were. The walk poses the parts of a
/// living animal again every frame, so the push is drawn over that pose; a dead body is posed no
/// more, so its flinch is dropped: added up frame after frame, it carried the parts away from the
/// carcass into the air.
pub fn gesture(
    mut commands: Commands,
    time: Res<Time>,
    mut beasts: Query<(Entity, &Beast, &mut Flinch, Has<Dead>), Without<Frozen>>,
    mut parts: Limbs,
) {
    for (entity, beast, mut flinch, dead) in &mut beasts {
        if dead {
            commands.entity(entity).remove::<Flinch>();
            continue;
        }
        flinch.age += time.delta_secs();
        let push = flinch.push * (1.0 - flinch.age / FLINCH).max(0.0);
        for part in beast.parts.iter().flatten() {
            if let Ok(mut place) = parts.get_mut(*part) {
                place.translation += push;
            }
        }
        if flinch.age >= FLINCH {
            commands.entity(entity).remove::<Flinch>();
        }
    }
}
