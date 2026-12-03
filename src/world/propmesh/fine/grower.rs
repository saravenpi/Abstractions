//! The grower a near plant is built with: its two sheets, its recipe, a stable jitter and the pieces every
//! habit shares: a tapering limb in its bark, one leaf card, and a tuft of them.

use bevy::prelude::*;

use super::pipe::{Card, Pipe, Skin, card, tube};
use super::recipe::{Recipe, jitter};
use super::sheet::Sheet;
use crate::world::propmesh::tune::{BLUSH, WARM};

/// Linear RGB of snow on a bough.
const SNOW: [f32; 3] = [0.85, 0.9, 1.0];

/// A near plant being built, base at the origin, +Y up, in metres.
pub struct Grower {
    /// Its wood: trunk, branches, bodies and fruit.
    pub wood: Sheet,
    /// Its leaves and petals.
    pub leaf: Sheet,
    /// What it is built from.
    pub recipe: Recipe,
    /// The middle of its crown, which its leaves shade as a volume round.
    pub heart: Vec3,
}

impl Grower {
    /// Returns an empty grower for `recipe`, its crown round the middle of its height.
    pub fn new(recipe: Recipe) -> Self {
        Self {
            wood: Sheet::default(),
            leaf: Sheet::default(),
            recipe,
            heart: Vec3::Y * recipe.height * 0.6,
        }
    }

    /// Returns a stable value in `[-1, 1]` for draw number `i`.
    pub fn rand(&self, i: u32) -> f32 {
        jitter(self.recipe.seed, i)
    }

    /// Returns a stable value in `[0, 1]` for draw number `i`.
    pub fn unit(&self, i: u32) -> f32 {
        0.5 + 0.5 * self.rand(i)
    }

    /// Returns the unit direction at `angle` radians round the vertical, lifted by `rise`.
    pub fn round(angle: f32, rise: f32) -> Vec3 {
        Vec3::new(angle.cos(), rise, angle.sin()).normalize_or(Vec3::Y)
    }

    /// Adds a limb through `path` in the bark and the colour of the plant, `sides` corners round, tapering
    /// from the first radius of `radii` to the second.
    pub fn limb(&mut self, path: &[Vec3], (foot, tip): (f32, f32), sides: usize) {
        let last = path.len().saturating_sub(1).max(1) as f32;
        let radii: Vec<f32> = (0..path.len())
            .map(|i| foot + (tip - foot) * i as f32 / last)
            .collect();
        let pipe = Pipe {
            path,
            radii: &radii,
            sides,
            skin: Skin::Bark(self.recipe.bark),
            colour: self.recipe.stem,
            ribs: (0, 0.0, 0),
        };
        tube(&mut self.wood, &pipe);
    }

    /// Returns the colour of leaf number `i` at `at`: the leaf colour of the plant, darker and cooler towards
    /// the middle of the crown and warmer on its outside, by [`WARM`], a little lighter or darker and warmer
    /// or cooler from leaf to leaf, white under snow. In autumn the leaves on top and outside, in the most
    /// light, turn to the red of the species first, up to [`BLUSH`] of the way; those in shade stay gold.
    pub fn tint(&self, i: u32, at: Vec3) -> [f32; 3] {
        let r = self.recipe;
        let base = Vec3::from(r.leaves.unwrap_or(r.stem));
        let off = at - self.heart;
        let depth = (off.length() / r.reach.max(0.1)).clamp(0.0, 1.0);
        let sun = (0.5 + 0.5 * off.normalize_or(Vec3::Y).y) * depth;
        let turn = BLUSH * sun * sun * (0.7 + 0.3 * self.unit(i + 950));
        let base = base.lerp(r.blush.map_or(base, Vec3::from), turn);
        let light = (0.62 + 0.38 * depth) * (0.9 + 0.2 * self.unit(i + 500));
        let warm = 1.0 + 0.12 * self.rand(i + 900) + WARM * (depth - 0.5);
        let leaf = Vec3::new(base.x * warm, base.y, base.z / warm) * light;
        let snowed = self.recipe.snow && i.is_multiple_of(2);
        leaf.lerp(Vec3::from(SNOW), if snowed { 0.7 } else { 0.0 })
            .to_array()
    }

    /// Adds leaf card number `i` of the leaf of the plant, from `at` along `dir`, `size` metres long. It hangs
    /// as far as the species droops and rolls about its length by a seeded angle.
    pub fn spray(&mut self, at: Vec3, dir: Vec3, (i, size): (u32, f32)) {
        let dir = dir.normalize_or(Vec3::Y);
        let roll = Vec3::new(self.rand(i + 100), self.rand(i + 200), self.rand(i + 250));
        let side = dir.cross(roll).normalize_or(dir.any_orthonormal_vector());
        let leaf = Card {
            from: at,
            along: dir * size,
            side: side * size * 0.5 * self.recipe.leaf.aspect(),
            bend: Vec3::NEG_Y * size * (0.15 + 0.45 * self.recipe.droop),
            leaf: self.recipe.leaf,
            colour: self.tint(i, at + dir * size * 0.5),
            puff: self.heart,
            rows: 2,
        };
        card(&mut self.leaf, &leaf);
    }

    /// Adds tuft number `i`: `count` leaf cards from `at`, fanned round `dir`, each about the leaf size of the
    /// plant long. A bare plant grows none.
    pub fn tuft(&mut self, at: Vec3, dir: Vec3, (i, count): (u32, u32)) {
        if self.recipe.leaves.is_none() {
            return;
        }
        let dir = dir.normalize_or(Vec3::Y);
        for k in 0..count {
            let n = i * 16 + k;
            let wild = Vec3::new(
                self.rand(n + 1000),
                0.2 + 0.6 * self.rand(n + 2000),
                self.rand(n + 3000),
            );
            let size = self.recipe.leaf_size * (0.8 + 0.4 * self.unit(n + 300));
            self.spray(at, dir * 0.7 + wild, (n, size));
        }
    }
}
