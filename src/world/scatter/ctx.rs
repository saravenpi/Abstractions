//! What one pass over a chunk needs to look up the world, read once per chunk.

use bevy::prelude::*;

use super::air::{Air, still};
use super::chunk_center;
use super::cover::Cover;
use super::density::Fields;
use super::grow::Flora;
use super::metric::Metric;
use super::relief::Relief;
use super::tracts::Tracts;
use super::woods::Woods;
use crate::world::{Biome, Lines, Surface, Terrain};

/// What one pass over a chunk needs to look up the world.
pub struct Ctx<'a> {
    /// The view of the planet the chunk belongs to.
    pub terrain: &'a Terrain,
    /// Chart position of the chunk center.
    pub center: Vec2,
    /// Patch noise behind the plant densities.
    pub fields: Fields,
    /// True-metre measure of the chunk.
    pub metric: Metric,
    /// Visible ground of the chunk. The legacy plane has none and reads the analytic ground.
    pub relief: Option<Relief<'a>>,
    /// Climate over the chunk. The legacy plane has none and grows as it always did.
    pub air: Option<Air>,
    /// The plant species of a living or dead planet, or none where the tables of home grow.
    pub flora: Option<Flora>,
    /// The plant cover over the chunk of a living planet, or none where the tables of home grow.
    pub cover: Option<Cover>,
    /// Chart position and room of every grown big plant already placed, whose shade the undergrowth seeks.
    pub canopy: Vec<(Vec2, f32)>,
    /// The forest field of a planet that grows trees, or none.
    pub woods: Option<Woods>,
    /// Mean forest density over the chunk, from 0 to 1, read once its context is made.
    pub wooded: f32,
    /// The tree, rock and snow heights the climate gives at the chunk centre on a planet large enough for
    /// plates, read once: they barely change across a chunk. None where each biome keeps its tuned metres.
    pub lines: Option<Lines>,
    /// What the tracts of the chunk let its forest field grow, where it has one and the climate moves.
    pub tracts: Option<Tracts>,
}

/// Returns the climate lines at the centre of chunk `coord` of `terrain` where it lies on a globe, and its
/// tracts where it grows a forest field under a climate that moves.
fn lay(
    terrain: &Terrain,
    coord: IVec2,
    (globe, forest): (bool, bool),
) -> (Option<Lines>, Option<Tracts>) {
    let c = chunk_center(coord);
    let lines = globe.then(|| terrain.climate_lines(c.x, c.y)).flatten();
    (lines, forest.then(|| Tracts::new(terrain, coord)).flatten())
}

impl Ctx<'_> {
    /// Returns what covers ground `height` metres above the sea with `slope` in `biome`, under the tree, rock
    /// and snow heights the ground of the chunk is painted with.
    pub(super) fn cover_at(&self, height: f32, slope: f32, biome: Biome) -> Surface {
        let lines = self.lines.unwrap_or_else(|| Lines::of(biome));
        let lands = self.terrain.globe().lands();
        lands.surface_under(height, slope, biome, lines)
    }
}

impl<'a> Ctx<'a> {
    /// Returns the context of chunk `coord` of `terrain` over its visible ground `relief`, if any: its noise,
    /// measure, climate, flora, plant cover, forest field, tracts and lines, with no canopy yet and its
    /// woodland not read.
    pub fn new(terrain: &'a Terrain, coord: IVec2, relief: Option<Relief<'a>>) -> Self {
        let center = chunk_center(coord);
        let air = relief
            .as_ref()
            .filter(|_| !still())
            .map(|_| Air::new(terrain, coord));
        let flora = Flora::of(terrain, center);
        let patchy = flora
            .as_ref()
            .filter(|f| !f.growers.is_empty())
            .map(|f| f.patchiness);
        let woods = flora.as_ref().and_then(|f| Woods::of(terrain, f));
        let forested = woods.is_some() && air.is_some();
        let (lines, tracts) = lay(terrain, coord, (relief.is_some(), forested));
        Self {
            terrain,
            center,
            fields: Fields::new(terrain.seed()),
            metric: Metric::of(terrain, center),
            cover: patchy.map(|p| Cover::new(terrain, coord, p, air.as_ref())),
            air,
            flora,
            relief,
            canopy: Vec::new(),
            woods,
            wooded: 0.0,
            lines,
            tracts,
        }
    }
}
