//! The paint of a point of a body, as the plan of creature realism fixes it for the coat track: a
//! [`Spot`] says where the point lies in body terms, [`paint`] gives its colour and finish.
//!
//! This is the hide's own stand-in until the coat track lands `life::body::fine::zone` with the same
//! three items: it paints with the coat of the part the point follows, in the frame of that part, as
//! the near skins do. When the coat track merges, this file goes and the hide reads `fine::zone`.

use bevy::math::Vec3;

use crate::life::body::fine::{Coat, Cover, Look, tissue, wear};
use crate::life::body::frame;

/// Where a point of a body lies, in body terms, at rest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// Position in the body frame at rest, metres.
    pub at: Vec3,
    /// Outward unit normal in the body frame at rest.
    pub normal: Vec3,
    /// Index of the part whose bone this point follows most.
    pub part: u8,
    /// Share along that part from its socket (0) to its tip (1).
    pub along: f32,
}

/// The paint of one point: linear RGB colour and the finish index of its covering.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paint {
    /// Linear RGB colour.
    pub colour: [f32; 3],
    /// Index of its covering in [`Cover::ALL`].
    pub finish: u8,
}

/// Returns the paint of `spot` on the species of `look`: the coat of its part at that point, or a
/// plain grey for a part with no tissue.
pub fn paint(look: &Look, spot: &Spot) -> Paint {
    let index = usize::from(spot.part);
    let species = look.species;
    let part = &species.body.parts[index];
    let finish =
        wear(species, index).map_or(0, |c| Cover::ALL.iter().position(|a| *a == c).unwrap_or(0));
    let Some(tissue) = tissue(species, part) else {
        return Paint {
            colour: [0.5; 3],
            finish: finish as u8,
        };
    };
    let (at, turn) = frame(&species.body.parts, index);
    let back = turn.inverse();
    let colour = Coat::of(look, index, tissue).tone(back * (spot.at - at), back * spot.normal);
    Paint {
        colour,
        finish: finish as u8,
    }
}
