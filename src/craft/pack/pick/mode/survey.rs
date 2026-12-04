//! What a shaped dig would do, read before it is made: how many cells of ground it removes, how many
//! cells of air it fills, and the first cell the pick may not remove. The depth and tier gate of a
//! freeform dig holds for every cell removed, so no block or level dig goes past it sideways.

use std::cell::Cell;
use std::f32::consts::PI;

use bevy::math::DVec3;
use bevy::prelude::*;

use super::super::dig::dug_mineral;
use super::super::limit::refusal;
use super::super::tier::mineral_tier;
use crate::universe::BodyId;
use crate::world::Globe;
use crate::world::digs::Digs;
use crate::world::globe::Grain;
use crate::world::vox::tune::{CELL, FREE_REACH};
use crate::world::vox::{Lit, RegionKey, Vox, locate, point};

/// One lattice cell as a shaped dig meets it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    /// Metres its middle lies under the ground before anyone dug it: negative above it.
    pub depth: f32,
    /// Whether it is air: nothing to remove, something to fill.
    pub air: bool,
    /// The tier of pick its stone needs.
    pub need: u8,
}

/// What a shaped dig would do.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Survey {
    /// Cells of ground it removes.
    pub removed: u32,
    /// Cells of air it fills.
    pub filled: u32,
    /// Why a pick of the tier may not remove one of the cells, when it may not.
    pub refusal: Option<String>,
}

/// Returns what a dig over `cells` would do with a pick of `tier`. Each cell comes with true when
/// the dig carves it and false when it fills it, and `probe` reads it.
pub fn survey(
    cells: impl Iterator<Item = (IVec3, bool)>,
    probe: impl Fn(IVec3) -> Sample,
    tier: u8,
) -> Survey {
    let mut found = Survey::default();
    for (at, carve) in cells {
        let cell = probe(at);
        match (carve, cell.air) {
            (true, false) => {
                found.removed += 1;
                let refused = || refusal(cell.depth, tier, cell.need);
                found.refusal = found.refusal.take().or_else(refused);
            }
            (false, true) => found.filled += 1,
            _ => {}
        }
    }
    found
}

/// Returns the chunks of ore a shaped dig that removes `removed` cells spills, when a freeform dig
/// of `depth` metres spills `want`: as many for the same volume, and one at least for any ground
/// removed.
pub fn chunks(want: u16, removed: u32, depth: f32) -> u16 {
    if removed == 0 {
        return 0;
    }
    let free = 4.0 / 3.0 * PI * (depth * FREE_REACH).powi(3);
    let volume = removed as f32 * CELL.powi(3);
    ((f32::from(want) * volume / free).round() as u16).max(1)
}

/// Reads the cells of the lattice of one region for a survey: the ground the planet gave, the
/// craters, and the dug regions.
pub struct Probe<'a> {
    /// The planet.
    pub globe: &'a Globe,
    /// Which body it is, and the region whose lattice the cells are counted in.
    pub place: (BodyId, RegionKey),
    /// The crater stamps.
    pub digs: &'a Digs,
    /// The dug regions, and those that live.
    pub dug: (&'a Vox, Option<&'a Lit>),
    /// The column read last: its place, the radius of its first ground and the depth of its craters.
    pub last: Cell<Option<(IVec2, f64, f32)>>,
}

impl Probe<'_> {
    /// Returns the radius of the ground the planet gave in the column `column` that holds planet
    /// position `pos`, and the depth of the craters there, read once for a whole column.
    fn ground(&self, column: IVec2, pos: DVec3) -> (f64, f32) {
        if let Some((at, first, crater)) = self.last.get()
            && at == column
        {
            return (first, crater);
        }
        let dir = pos.normalize_or(DVec3::Y);
        let radius = self.globe.radius();
        let first = radius + f64::from(self.globe.height_seen(dir, Grain::Fine));
        let crater = self.digs.depth_at(self.place.0, dir, radius);
        self.last.set(Some((column, first, crater)));
        (first, crater)
    }

    /// Returns the cell whose low corner is lattice point `at`, read at its middle. Inside the
    /// footprint of a dug region the region says whether it is air, and a region not yet alive counts
    /// as ground; elsewhere the height of the ground and its craters say it.
    pub fn cell(&self, at: IVec3) -> Sample {
        let scale = (self.globe.leaf_level(), self.globe.radius());
        let pos = point(self.place.1, scale, at.as_vec3() + Vec3::splat(0.5));
        let (first, crater) = self.ground(at.xz(), pos);
        let depth = (first - pos.length()) as f32;
        let (key, local) = locate(pos, scale);
        let (vox, lit) = self.dug;
        let air = match vox.covers(self.place.0, key, local.floor().as_ivec3()) {
            true => lit.is_some_and(|lit| lit.air(pos)),
            false => depth < crater,
        };
        let stone = || dug_mineral(self.globe.record(), self.globe.seed(), pos, depth.max(0.0));
        let need = if air { 0 } else { mineral_tier(stone()) };
        Sample { depth, air, need }
    }
}
