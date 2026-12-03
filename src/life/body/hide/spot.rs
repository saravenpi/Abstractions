//! The spots of a hide: where each of its points lies in body terms, the part it follows most and how
//! far along that part, and the colour the coat gives it there.

use bevy::math::{Quat, Vec3};

use super::Hide;
use super::zone::{Spot, paint};
use crate::life::Species;
use crate::life::body::fine::Look;
use crate::life::body::{Part, frames};

/// Returns the share along `part`, at `local` in its own frame, from its socket (0) to its tip (1):
/// down its length for a hanging part, from its front to its back for a centred one.
fn along(part: &Part, local: Vec3) -> f32 {
    let share = match part.shape.hangs() {
        true => -local.y / part.size.y.max(1e-4),
        false => 0.5 + local.z / part.size.z.max(1e-4),
    };
    share.clamp(0.0, 1.0)
}

/// Returns the spot of the point at `at` facing `normal` on `parts` at rest in `frames`, which
/// follows part `part` most.
pub fn spot(
    parts: &[Part],
    frames: &[(Vec3, Quat)],
    (at, normal): (Vec3, Vec3),
    part: u16,
) -> Spot {
    let index = usize::from(part);
    let (origin, turn) = frames[index];
    Spot {
        at,
        normal,
        part: part as u8,
        along: along(&parts[index], turn.inverse() * (at - origin)),
    }
}

/// Paints every point of `hide` with the coat of `species` at its spot.
pub fn dress(species: &Species, hide: &mut Hide) {
    let look = Look::of(species);
    let parts = &species.body.parts;
    let rest = frames(parts);
    let points = hide.points.iter().zip(&hide.normals).zip(&hide.joints);
    hide.colours = points
        .map(|((&at, &normal), joints)| {
            paint(&look, &spot(parts, &rest, (at, normal), joints[0])).colour
        })
        .collect();
}
