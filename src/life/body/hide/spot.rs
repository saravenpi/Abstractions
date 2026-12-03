//! The spots of a hide: where each of its points lies in body terms, the part it follows most and how
//! far along that part, and the colour and the finish the coat gives it there.

use bevy::math::{Quat, Vec3};

use super::Hide;
use crate::life::Species;
use crate::life::body::fine::zone::{Bone, Genes, MEAN_AGE, Spot, colour};
use crate::life::body::fine::{Cover, Look, tissue, wear};
use crate::life::body::{Part, frames};

/// Grey of a part with no tissue.
const BARE: [f32; 3] = [0.5; 3];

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

/// Paints every point of `hide` with the coat of `species` at its spot, at the mean age of the
/// species, and gives it the finish of the covering of its part. The genes of the species and the
/// bone of each part are read once.
pub fn dress(species: &Species, hide: &mut Hide) {
    let genes = Genes::of(&Look::of(species));
    let body = &species.body;
    let rest = frames(&body.parts);
    let bones: Vec<(Bone, [f32; 3], Cover)> = (0..body.parts.len())
        .map(|i| {
            let own = tissue(species, &body.parts[i]).map_or(BARE, |t| t.colour);
            (
                Bone::of(body, i),
                own,
                wear(species, i).unwrap_or(Cover::Skin),
            )
        })
        .collect();
    let points = hide.points.iter().zip(&hide.normals).zip(&hide.joints);
    let (colours, finishes): (Vec<[f32; 3]>, Vec<u8>) = points
        .map(|((&at, &normal), joints)| {
            let (bone, own, cover) = &bones[usize::from(joints[0])];
            let spot = spot(&body.parts, &rest, (at, normal), joints[0]);
            (
                colour(&genes, bone, &spot, (*own, *cover), MEAN_AGE),
                *cover as u8,
            )
        })
        .unzip();
    hide.colours = colours;
    hide.finishes = finishes;
}
