//! The pit a freeform blow works on: the lattice point of solid ground nearest the point struck, on
//! the cell struck or the one under it. A pit is the smallest hole the dug ground can show, the half
//! metre around one lattice point, and it opens once the blows have put in the energy its solid
//! ground takes to break: its volume, less what of it already stands in the air above the ground,
//! by the energy a cubic metre of its soil or stone takes.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::super::bite::{fracture, meets};
use super::super::hollow::Pit;
use super::super::strike::host;
use super::DigMode;
use super::survey::{Probe, Sample};
use crate::universe::BodyId;
use crate::world::Globe;
use crate::world::digs::Digs;
use crate::world::vox::tune::CELL;
use crate::world::vox::{Lit, Vox, locate};

/// The pit a freeform blow works on, with what opening it removes and takes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dent {
    /// The lattice point that opens.
    pub pit: Pit,
    /// Cubic metres of solid ground opening it removes.
    pub volume: f32,
    /// Joules the blows must put in to open it.
    pub need: f32,
}

/// Returns the share of the half metre around a lattice point `depth` metres under the first
/// ground that is solid: all of it a quarter of a metre down, half of it at the ground, read as
/// half at least, since a point above the ground is no pit.
pub fn solid_share(depth: f32) -> f32 {
    (depth / CELL + 0.5).clamp(0.5, 1.0)
}

/// Returns the twelve lattice points a blow at `local`, in cells of its region, may open: the
/// corners of the cell it lands in and the four under them.
fn around(local: Vec3) -> impl Iterator<Item = IVec3> {
    let low = local.floor().as_ivec3();
    (0..12).map(move |k| low + IVec3::new(k & 1, k / 4 - 1, (k >> 1) & 1))
}

/// Returns the dent of a pit at lattice point `at` that `probe` reads as `sample`.
fn dent(probe: &Probe, at: IVec3, sample: Sample) -> Dent {
    let stone = sample.stone.unwrap_or_else(|| host(probe.globe.record()));
    let volume = CELL.powi(3) * solid_share(sample.depth);
    let pit = Pit {
        body: probe.place.0,
        key: probe.place.1,
        at,
        mode: DigMode::Free,
    };
    Dent {
        pit,
        volume,
        need: volume * fracture(meets(sample.depth, stone), stone),
    }
}

/// Returns the pit a freeform blow at planet position `pos` of `body` on `globe` works on, read
/// through the crater stamps `digs` and the regions `dug`: the solid lattice point nearest the
/// blow, or the nearest point at all where none around it is solid.
pub fn pit(
    globe: &Globe,
    digs: &Digs,
    dug: (&Vox, Option<&Lit>),
    (body, pos): (BodyId, DVec3),
) -> Dent {
    let (key, local) = locate(pos, (globe.leaf_level(), globe.radius()));
    let local = local.as_vec3();
    let probe = Probe {
        globe,
        place: (body, key),
        digs,
        dug,
        last: default(),
    };
    let rank = |at: IVec3| {
        let sample = probe.point(at);
        let far = at.as_vec3().distance(local) + if sample.stone.is_some() { 0.0 } else { 100.0 };
        (far, at, sample)
    };
    let nearest = around(local).map(rank).min_by(|a, b| a.0.total_cmp(&b.0));
    let (_, at, sample) = nearest.unwrap_or_else(|| rank(local.round().as_ivec3()));
    dent(&probe, at, sample)
}
