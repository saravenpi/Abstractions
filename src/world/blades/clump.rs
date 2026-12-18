//! The clumps blades grow in: one clump a cell of a grid of [`CLUMP`] metres, its middle jittered in its cell,
//! and every blade belonging to the clump whose middle is nearest, as the cells of a Voronoi diagram. The
//! blades of a clump lean the same way, stand about as tall, share a tint, and are drawn toward its middle,
//! so a field reads as tufts and patches instead of an even fur.
//!
//! A clump is a pure function of the seed of the planet and its global cell, so two tiles that share a clump
//! grow it the same.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::ground::Ground;
use super::kind::Kind;
use super::tune::{CLUMP, TILE};
use crate::universe::hash::mix;
use crate::world::mesh::GRID_STEP;
use crate::world::{Biome, SEA_LEVEL, Terrain};

/// Cells of the clump grid along a side of the table of one tile: those the tile spans and one more around.
const SIDE: i32 = (TILE / CLUMP) as i32 + 3;

/// Radians a blade turns from the way its clump leans, at most to either side.
const SPREAD: f32 = 0.6;

/// One clump of blades.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clump {
    /// Chart position of its middle.
    pub centre: Vec2,
    /// Unit direction, in chart axes, its blades lean toward.
    pub facing: Vec2,
    /// Height of its blades as a share of the height of its kind.
    pub height: f32,
    /// Its tint, -1 (darker) to 1 (lighter).
    pub tint: f32,
    /// What it grows as.
    pub kind: Kind,
}

/// One blade placed in its clump.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sprig {
    /// Chart position of its root.
    pub at: Vec2,
    /// Its lean at the tip, in chart axes, as a share of its height.
    pub lean: Vec2,
    /// Its height as a share of the tallest blade of the turf.
    pub height: f32,
    /// Its width as a share of the usual width.
    pub width: f32,
    /// The seed of its sway and its shade, 0 to 1, mostly that of its clump.
    pub seed: f32,
}

/// The clumps around one tile.
pub struct Clumps {
    /// Chart position of the low corner of the tile.
    corner: Vec2,
    /// The cell of the first clump of the table.
    first: IVec2,
    /// The clumps, [`SIDE`] cells a row, the first index along x.
    table: Vec<Clump>,
}

/// Returns the unit value of bits 40 and up of `x`.
pub fn unit(x: u64) -> f32 {
    (x >> 40) as f32 / (1u64 << 24) as f32
}

/// Returns the biome of the clump whose middle is at `t`, its share across the tile from 0 to 1 on both axes,
/// among the biomes at the four corners of the tile, picked by `roll` with the weights of the corners: a border
/// between two biomes is dithered clump by clump.
fn biome_at(biomes: &[Biome; 4], t: Vec2, roll: f32) -> Biome {
    let weights = [
        (1.0 - t.x) * (1.0 - t.y),
        t.x * (1.0 - t.y),
        (1.0 - t.x) * t.y,
        t.x * t.y,
    ];
    let mut sum = 0.0;
    for (biome, weight) in biomes.iter().zip(weights) {
        sum += weight;
        if roll < sum {
            return *biome;
        }
    }
    biomes[3]
}

/// Returns the clump of chart cell `cell`, whose global cell is `id`, on a planet of seed `seed` whose sea
/// reaches `sea` (none on a dry planet), over `ground` with the biomes at its corners.
fn clump(
    cell: IVec2,
    (id, seed): (IVec2, u64),
    ground: &Ground,
    (biomes, sea): (&[Biome; 4], bool),
) -> Clump {
    let h = mix(seed ^ mix(((id.x as u32 as u64) << 32) | id.y as u32 as u64));
    let roll = |k: u64| unit(mix(h ^ k));
    let centre = (cell.as_vec2() + Vec2::splat(0.15) + Vec2::new(roll(1), roll(2)) * 0.7) * CLUMP;
    let t = ((centre - ground.corner) / TILE).clamp(Vec2::ZERO, Vec2::ONE);
    let rise = ground
        .height(t * TILE / GRID_STEP)
        .map(|y| y - SEA_LEVEL)
        .filter(|_| sea);
    let biome = biome_at(biomes, t, roll(3));
    Clump {
        centre,
        facing: Vec2::from_angle(TAU * roll(4)),
        height: 0.75 + 0.5 * roll(5),
        tint: 2.0 * roll(6) - 1.0,
        kind: Kind::of(biome, rise, roll(7)),
    }
}

impl Clumps {
    /// Returns the clumps around the tile of `ground` in `terrain`, reading the biome at its four corners.
    pub fn of(terrain: &Terrain, ground: &Ground) -> Self {
        let corner = ground.corner;
        let first = (corner / CLUMP).floor().as_ivec2() - IVec2::ONE;
        let shift = terrain.shift(CLUMP);
        let at = |x: f32, z: f32| terrain.biome(corner.x + x * TILE, corner.y + z * TILE);
        let biomes = [at(0.0, 0.0), at(1.0, 0.0), at(0.0, 1.0), at(1.0, 1.0)];
        let sea = terrain.globe().has_sea();
        let seed = terrain.globe().seed();
        let table = (0..SIDE * SIDE)
            .map(|n| first + IVec2::new(n / SIDE, n % SIDE))
            .map(|cell| clump(cell, (cell + shift, seed), ground, (&biomes, sea)))
            .collect();
        Self {
            corner,
            first,
            table,
        }
    }

    /// Returns the clump whose middle is nearest to chart position `w` of the tile.
    pub fn nearest(&self, w: Vec2) -> &Clump {
        let home = (w / CLUMP).floor().as_ivec2() - self.first;
        let around = (-1..=1).flat_map(|x| (-1..=1).map(move |z| home + IVec2::new(x, z)));
        let inside = around.filter(|c| c.min_element() >= 0 && c.max_element() < SIDE);
        let clumps = inside.map(|c| &self.table[(c.x * SIDE + c.y) as usize]);
        let far = |c: &&Clump| c.centre.distance_squared(w);
        clumps
            .min_by(|a, b| far(a).total_cmp(&far(b)))
            .unwrap_or(&self.table[0])
    }

    /// Returns the blade drawn by hash `h` at chart position `w` of the tile, placed in its clump, or none where
    /// the kind of the clump grows too sparse for it.
    pub fn sprig(&self, w: Vec2, h: u64) -> Option<Sprig> {
        let roll = |k: u64| unit(mix(h ^ k));
        let clump = self.nearest(w);
        let form = clump.kind.form();
        if roll(5) >= form.density {
            return None;
        }
        let pulled = w + (clump.centre - w) * form.pull;
        let held = pulled.cmpge(self.corner).all() && pulled.cmplt(self.corner + TILE).all();
        let at = if held { pulled } else { w };
        let turn = Vec2::from_angle((roll(6) - 0.5) * 2.0 * SPREAD);
        let facing = match clump.kind {
            Kind::Tussock => (at - clump.centre).try_normalize().unwrap_or(clump.facing),
            _ => turn.rotate(clump.facing),
        };
        Some(Sprig {
            at,
            lean: facing * form.lean * (0.6 + 0.8 * roll(7)),
            height: form.height * clump.height * (0.72 + 0.56 * roll(8)),
            width: form.width * (0.85 + 0.3 * roll(10)),
            seed: 0.5 + 0.3 * clump.tint + 0.2 * (roll(9) - 0.5),
        })
    }
}
