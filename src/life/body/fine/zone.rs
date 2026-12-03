//! The paint of a body by region: where a point lies on the body at rest, and the colour and the
//! finish it takes there. A skin reads its colours from [`paint`] only, so it never decides a colour.

use bevy::math::Vec3;

use super::coat::{Coat, Cover, tissue};
use super::{Look, wear};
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
    /// Linear RGB colour, each channel from 0 to 1.
    pub colour: [f32; 3],
    /// Number of the covering in [`Cover::ALL`], which picks the material: `Cover::ALL[finish]`.
    pub finish: u8,
}

/// Grey a point takes on a part with no tissue.
const BARE: [f32; 3] = [0.5; 3];

/// Returns the paint of `spot` on the species of `look`.
pub fn paint(look: &Look, spot: &Spot) -> Paint {
    let parts = &look.species.body.parts;
    let index = usize::from(spot.part).min(parts.len().saturating_sub(1));
    let finish = wear(look.species, index).unwrap_or(Cover::Skin) as u8;
    let Some(tissue) = parts.get(index).and_then(|p| tissue(look.species, p)) else {
        return Paint {
            colour: BARE,
            finish,
        };
    };
    let (at, turn) = frame(parts, index);
    let back = turn.inverse();
    let coat = Coat::of(look, index, tissue);
    Paint {
        colour: coat.tone(back * (spot.at - at), back * spot.normal),
        finish,
    }
}
