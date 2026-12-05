//! What the tests of the paint by region share: the value of a colour, a spot on a part at rest, the
//! mean value of the back and the belly of a trunk, and a bone built by hand.

use bevy::math::{Quat, Vec3};

use crate::life::Species;
use crate::life::body::fine::Look;
use crate::life::body::fine::zone::{Bone, Spot, paint};
use crate::life::body::{PartKind, ShapeKind, frame};

/// Least step in value between two regions meant to read apart, as a share of the darker one.
pub const STEP: f32 = 0.1;

/// Returns the perceived value of a linear RGB colour, 0 for black to 1 for white.
pub fn value(colour: [f32; 3]) -> f32 {
    (0.2126 * colour[0] + 0.7152 * colour[1] + 0.0722 * colour[2]).powf(1.0 / 2.2)
}

/// Returns the spot of part `index` of `species` at its place at rest moved by `off`, facing
/// `normal`, `along` its length.
pub fn spot(species: &Species, index: usize, (off, normal): (Vec3, Vec3), along: f32) -> Spot {
    Spot {
        at: frame(&species.body.parts, index).0 + off,
        normal: normal.normalize(),
        part: index as u8,
        along,
    }
}

/// Returns the mean value of the back and of the belly of the trunk of `species`, over its length.
pub fn sides(species: &Species) -> (f32, f32) {
    let (look, size) = (Look::of(species), species.body.parts[0].size);
    let mean = |up: f32| {
        let values = (0..17).map(|k| {
            let off = Vec3::new(
                0.3 * size.x,
                0.4 * up * size.y,
                (k as f32 / 16.0 - 0.5) * size.z,
            );
            let facing = Vec3::new(0.6, 0.8 * up, 0.0);
            value(paint(&look, &spot(species, 0, (off, facing), 0.5)).colour)
        });
        values.sum::<f32>() / 17.0
    };
    (mean(1.0), mean(-1.0))
}

/// Returns a bone of `kind`, link `tail` of a tail when given, 50 cm long and hanging at rest.
pub fn bone(kind: PartKind, tail: Option<(u8, u8)>) -> Bone {
    Bone {
        kind,
        shape: ShapeKind::Taper,
        side: 1,
        size: Vec3::new(0.1, 0.5, 0.1),
        rest: (Vec3::new(0.3, 0.5, 0.8), Quat::IDENTITY),
        tail,
    }
}
