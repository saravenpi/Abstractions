//! The forests of one planet: the noises of its forest field, how lush it is and where its home base keeps
//! the ground clear, so any place can be read, and what a chunk pass reads of it.
//!
//! A planet carries forests only where it grows trees: a dead, barren or airless world, and one without a
//! tree among its producers, has no forest field, and its trees stand as the plant cover alone makes them.

use bevy::prelude::*;
use noise::{NoiseFn, Perlin};

use super::forest::{Forest, Site, forest};
use super::grow::{Flora, growth};
use super::pass::{Ctx, Ground};
use super::sampler::Sampler;
use super::tracts::room_at;
use super::tune::{AIRLESS, CLOSURE, FOREST_CAP, PROP_TRIS, SALTS, SPANS};
use super::{BIG_CAP, SMALL_CAP, TRI_BUDGET};
use crate::climate::Climate;
use crate::world::globe::Reserve;
use crate::world::lands::thrive::climate_at;
use crate::world::{Lines, Terrain};

/// The tree architecture: trunk and branches.
const TREE: u8 = 0;

/// Temperature in kelvin and moisture the field reads where no climate is given: a mild wet place.
const MILD: (f32, f32) = (288.0, 0.6);

/// The forest field of one planet.
pub struct Woods {
    /// The noises of the forest regions and of the glades.
    noise: [Perlin; 2],
    /// How lush the planet is, from 0 to 1.
    lush: f32,
    /// The reserved ground of the home base, if the planet has one.
    reserve: Option<Reserve>,
}

impl Woods {
    /// Returns the forest field of `terrain` with the plant species `flora`, or nothing where no forest
    /// grows: no tree on land among its species, no plant at all, or no air.
    pub fn of(terrain: &Terrain, flora: &Flora) -> Option<Self> {
        let trees = flora.growers.iter().any(|g| g.arch == TREE && g.big());
        let air = terrain.globe().record().pressure as f32 >= AIRLESS;
        (trees && air && growth(terrain) > 0.0).then(|| Self {
            noise: SALTS.map(|salt| Perlin::new(terrain.seed() as u32 ^ salt)),
            lush: 1.0 - flora.patchiness,
            reserve: terrain.globe().reserve().copied(),
        })
    }

    /// Returns the metres from chart position `w` of `terrain` to the reserved ground, measured level.
    fn home(&self, terrain: &Terrain, w: Vec2) -> f32 {
        let Some(r) = self.reserve else {
            return f32::INFINITY;
        };
        let from = terrain.embed(w.x, 0.0, w.y) - r.centre;
        let level = (from - r.up * from.dot(r.up)).length() - r.radius;
        level.max(0.0) as f32
    }

    /// Returns the forest at chart position `w` of `terrain` in the climate `air`, `rise` metres above the
    /// sea on ground of `slope` whose plant cover is `soil`, where the tracts let the shares `room` stand.
    pub fn at(
        &self,
        terrain: &Terrain,
        w: Vec2,
        air: Option<&Climate>,
        (ground, room): ([f32; 3], [f32; 2]),
    ) -> Forest {
        let p = terrain.embed(w.x, 0.0, w.y);
        let read = |i: usize| self.noise[i].get((p / SPANS[i]).to_array()) as f32;
        let (temperature, moisture) = air.map_or(MILD, |a| (a.temperature, a.moisture));
        let [rise, slope, soil] = ground;
        forest(&Site {
            temperature,
            moisture,
            rise,
            slope,
            soil,
            lush: self.lush,
            noise: [read(0), read(1)],
            home: self.home(terrain, w),
            room,
        })
    }
}

/// Returns the share of the ground the crowns of the forest shade at chart position `w` of `terrain`, from 0
/// (open sky) to 1, read from the forest field and not from the trees that stand: the same wherever it is
/// asked, chunk loaded or not. It reads the plant species of the planet, two noises, the climate and the
/// ground there, and the tracts and the tree line of the place: cheap enough per patch of grass or per
/// insect, too dear per blade.
pub fn canopy_shade(terrain: &Terrain, w: Vec2) -> f32 {
    let Some(flora) = Flora::of(terrain, w) else {
        return 0.0;
    };
    let Some(woods) = Woods::of(terrain, &flora) else {
        return 0.0;
    };
    let air = climate_at(terrain, w);
    let wet = air.as_ref().map_or(0.5, |a| a.moisture.min(1.2));
    let soil = Sampler::new(terrain, flora.patchiness).at(terrain, w, wet)[0];
    let height = terrain.height(w.x, w.y);
    let rise = height - terrain.globe().sea_level();
    let room = room_at(terrain, w, height);
    woods
        .at(terrain, w, air.as_ref(), ([rise, 0.0, soil], room))
        .density
        * CLOSURE
}

/// Returns the most props and the most triangles the big or the small pass plants on a chunk that is
/// `wooded`, from 0 to 1, before its area is measured: more big props in a forest, within the triangles
/// their plain meshes may cost.
pub(super) fn limits(big: bool, wooded: f32) -> (usize, usize) {
    match big {
        true => {
            let more = (FOREST_CAP - BIG_CAP) as f32 * wooded.clamp(0.0, 1.0);
            (BIG_CAP + more as usize, PROP_TRIS)
        }
        false => (SMALL_CAP, TRI_BUDGET),
    }
}

impl Ctx<'_> {
    /// Returns the forest at chart position `w` over `at`, or no forest where the planet has no field.
    pub(super) fn forest(&self, w: Vec2, at: &Ground) -> Forest {
        let Some(woods) = &self.woods else {
            return Forest::NONE;
        };
        let air = self.air.as_ref().map(|a| a.at(w));
        let soil = self.cover.as_ref().map_or(1.0, |c| c.at(w)[0]);
        let rise = at.height - self.terrain.globe().sea_level();
        let lines = self.lines.unwrap_or_else(|| Lines::of(at.biome));
        let room = self
            .tracts
            .as_ref()
            .map_or([1.0; 2], |t| t.at(w, at.height, lines));
        woods.at(self.terrain, w, air, ([rise, at.slope, soil], room))
    }

    /// Returns the forest density at chart position `w`, 0 where the floor is too deep for anything.
    pub(super) fn density_at(&self, w: Vec2) -> f32 {
        self.look(w).map_or(0.0, |at| self.forest(w, &at).density)
    }

    /// Returns the mean forest density over the chunk, read at nine points: how much of a forest it is.
    pub(super) fn woodland(&self) -> f32 {
        if self.woods.is_none() {
            return 0.0;
        }
        let half = crate::world::CHUNK_SIZE * 0.4;
        let spots = (0..9).map(|i| Vec2::new((i % 3) as f32 - 1.0, (i / 3) as f32 - 1.0) * half);
        spots.map(|o| self.density_at(self.center + o)).sum::<f32>() / 9.0
    }
}
