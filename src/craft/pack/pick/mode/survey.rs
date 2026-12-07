//! What a shaped dig would do, read before it is made: how many cells of ground it removes, how
//! many cells of air it fills, the work its cells take to break and the first cell the pick may not
//! remove. The depth and tier gate of a freeform dig holds for every cell removed, so no block or
//! level dig goes past it sideways, and the dig takes the work of every cell it cuts, each by its
//! own stone.

use std::cell::Cell;

use bevy::math::DVec3;
use bevy::prelude::*;

use super::super::bite::{fracture, meets};
use super::super::dig::dug_mineral;
use super::super::limit::refusal;
use super::super::tier::mineral_tier;
use super::{DigMode, Target};
use crate::craft::matter::Mineral;
use crate::universe::BodyId;
use crate::world::Globe;
use crate::world::digs::Digs;
use crate::world::globe::Grain;
use crate::world::vox::tune::CELL;
use crate::world::vox::{Lit, RegionKey, Vox, locate, point};

/// One lattice cell or point as a dig meets it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    /// Metres it lies under the ground before anyone dug it: negative above it.
    pub depth: f32,
    /// The stone it is made of, or nothing for air: nothing to remove, something to fill.
    pub stone: Option<Mineral>,
}

/// What a shaped dig would do.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Survey {
    /// Cells of ground it removes.
    pub removed: u32,
    /// Cells of air it fills.
    pub filled: u32,
    /// Why a pick of the tier may not remove one of the cells, when it may not.
    pub refusal: Option<String>,
    /// Energy the cells it removes take to break, in joules: none when it removes nothing.
    pub work: f32,
}

impl Survey {
    /// Counts one cell of `stone` whose middle lies `depth` metres down as removed with a pick of
    /// `tier`: the energy its volume takes to break, as soil or as stone, and the refusal of the
    /// pick when it may not remove it.
    fn take(&mut self, (depth, stone): (f32, Mineral), tier: u8) {
        self.removed += 1;
        self.work += CELL.powi(3) * fracture(meets(depth, stone), stone);
        let refused = || refusal(depth, tier, mineral_tier(stone));
        self.refusal = self.refusal.take().or_else(refused);
    }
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
        match (carve, cell.stone) {
            (true, Some(stone)) => found.take((cell.depth, stone), tier),
            (false, None) => found.filled += 1,
            _ => {}
        }
    }
    found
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

    /// Returns the cell whose low corner is lattice point `at`, read at its middle.
    pub fn cell(&self, at: IVec3) -> Sample {
        self.read(at, Vec3::splat(0.5))
    }

    /// Returns the ground at lattice point `at` itself.
    pub fn point(&self, at: IVec3) -> Sample {
        self.read(at, Vec3::ZERO)
    }

    /// Returns the ground `off` cells past lattice point `at`. Inside the footprint of a dug region
    /// the region says whether it is air, and a region not yet alive counts as ground; elsewhere the
    /// height of the ground and its craters say it.
    fn read(&self, at: IVec3, off: Vec3) -> Sample {
        let scale = (self.globe.leaf_level(), self.globe.radius());
        let pos = point(self.place.1, scale, at.as_vec3() + off);
        let (first, crater) = self.ground(at.xz(), pos);
        let depth = (first - pos.length()) as f32;
        let (key, local) = locate(pos, scale);
        let (vox, lit) = self.dug;
        let air = match vox.covers(self.place.0, key, local.floor().as_ivec3()) {
            true => lit.is_some_and(|lit| lit.air(pos)),
            false => depth < crater,
        };
        let stone = || dug_mineral(self.globe.record(), self.globe.seed(), pos, depth.max(0.0));
        Sample {
            depth,
            stone: (!air).then(stone),
        }
    }

    /// Returns what a dig of `mode` on `target` would do with a pick of `tier`: the cells of the
    /// column of a level dig, of the block of any other.
    pub fn found(&self, mode: DigMode, target: &Target, tier: u8) -> Survey {
        let cell = |at: IVec3| self.cell(at);
        match mode {
            DigMode::Level => survey(target.level_cells(), cell, tier),
            _ => survey(target.block_cells(), cell, tier),
        }
    }
}
