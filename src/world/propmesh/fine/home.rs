//! The recipes of the plants of home, the ones with no species: each tree, cactus and bush takes the sizes
//! and the colours of its plain mesh, and the habit, the bark and the leaf of the plant it is named after.

use bevy::math::Vec3;

use super::recipe::{Habit, Recipe};
use crate::world::propmesh::Plant;
use crate::world::propmesh::cover::{Bark, Leaf};
use crate::world::shapes::srgb;

/// One plant of home: its habit, then its height, its girth, its bole and its reach, its bark, its leaf and
/// the length of a leaf card, the sRGB of its wood and the sRGB of its leaves.
type Home = (
    Habit,
    [f32; 4],
    Bark,
    (Leaf, f32),
    [f32; 3],
    Option<[f32; 3]>,
);

/// The plants of home that have a near look, in [`Plant`] order from the oak to the dead bush.
#[rustfmt::skip]
const HOMES: [Home; 15] = [
    (Habit::Spreading, [3.7, 0.3, 0.42, 1.6], Bark::Furrowed, (Leaf::Lobed, 0.6),
        [0.36, 0.24, 0.14], Some([0.2, 0.46, 0.18])),
    (Habit::Excurrent, [4.5, 0.26, 0.2, 1.6], Bark::Plated, (Leaf::Needles, 1.0),
        [0.34, 0.22, 0.13], Some([0.13, 0.38, 0.2])),
    (Habit::Spreading, [3.7, 0.26, 0.4, 1.6], Bark::Smooth, (Leaf::Spray, 0.55),
        [0.4, 0.27, 0.2], Some([0.97, 0.66, 0.76])),
    (Habit::Excurrent, [4.5, 0.26, 0.2, 1.6], Bark::Plated, (Leaf::Needles, 1.0),
        [0.34, 0.22, 0.13], Some([0.13, 0.36, 0.2])),
    (Habit::Palm, [3.6, 0.26, 0.9, 2.0], Bark::Ringed, (Leaf::Frond, 2.0),
        [0.58, 0.44, 0.28], Some([0.2, 0.58, 0.25])),
    (Habit::Spreading, [4.4, 0.2, 0.5, 1.1], Bark::Smooth, (Leaf::Spray, 0.45),
        [0.9, 0.89, 0.82], Some([0.52, 0.72, 0.26])),
    (Habit::Spreading, [5.9, 0.55, 0.4, 2.5], Bark::Furrowed, (Leaf::Lobed, 0.75),
        [0.34, 0.23, 0.14], Some([0.16, 0.4, 0.15])),
    (Habit::Spreading, [3.8, 0.28, 0.45, 1.1], Bark::Furrowed, (Leaf::Spray, 0.5),
        [0.4, 0.34, 0.3], None),
    (Habit::Cane, [5.0, 0.1, 0.0, 0.5], Bark::Ringed, (Leaf::Blade, 0.5),
        [0.55, 0.72, 0.28], Some([0.35, 0.62, 0.22])),
    (Habit::Weeping, [4.9, 0.45, 0.55, 2.1], Bark::Furrowed, (Leaf::Spray, 0.6),
        [0.3, 0.24, 0.17], Some([0.56, 0.74, 0.34])),
    (Habit::Column, [3.0, 0.32, 0.0, 0.8], Bark::Smooth, (Leaf::Plain, 0.2),
        [0.28, 0.52, 0.3], None),
    (Habit::Barrel, [0.82, 0.45, 0.0, 0.45], Bark::Smooth, (Leaf::Plain, 0.2),
        [0.3, 0.55, 0.3], None),
    (Habit::Shrub, [0.85, 0.04, 0.0, 0.9], Bark::Furrowed, (Leaf::Spray, 0.4),
        [0.3, 0.22, 0.14], Some([0.2, 0.45, 0.17])),
    (Habit::Shrub, [0.85, 0.04, 0.0, 0.9], Bark::Furrowed, (Leaf::Spray, 0.4),
        [0.3, 0.22, 0.14], Some([0.18, 0.4, 0.16])),
    (Habit::Shrub, [0.9, 0.03, 0.0, 0.6], Bark::Furrowed, (Leaf::Spray, 0.4),
        [0.5, 0.42, 0.32], None),
];

/// How dense the foliage of each plant of home is, from 0 to 1, in the order of [`HOMES`]: the oaks carry a
/// full crown, the birch and the bamboo an open one, and what has no crown has none.
const MASS: [f32; 15] = [
    0.8, 0.7, 0.6, 0.5, 0.4, 0.25, 0.9, 0.0, 0.2, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0,
];

/// Returns the linear RGB of the sRGB colour `c`.
fn linear(c: [f32; 3]) -> [f32; 3] {
    let [r, g, b, _] = srgb(c[0], c[1], c[2]);
    [r, g, b]
}

/// Returns the sRGB of the flowers and of the fruit of `plant`, and whether snow lies on it.
fn dress(plant: Plant) -> (Option<[f32; 3]>, Option<[f32; 3]>, bool) {
    match plant {
        Plant::Cherry => (Some([1.0, 0.8, 0.86]), None, false),
        Plant::SnowPine => (None, None, true),
        Plant::Palm => (None, Some([0.4, 0.28, 0.16]), false),
        Plant::RoundCactus => (Some([0.95, 0.4, 0.55]), None, false),
        Plant::BerryBush => (None, Some([0.85, 0.1, 0.2]), false),
        _ => (None, None, false),
    }
}

/// Returns the recipe of the near look of `plant` of home in its variant `variant`, or nothing for a plant
/// that keeps its plain mesh: logs, stones and sea life. The variant makes it a little shorter or taller, as
/// it does the plain mesh, and gives it its own jitter.
pub fn of_home(plant: Plant, variant: usize) -> Option<Recipe> {
    let (habit, [height, girth, bole, reach], bark, (leaf, leaf_size), stem, leaves) =
        *HOMES.get(plant as usize)?;
    let ((flowers, fruit, snow), v) = (dress(plant), variant as f32 - 1.0);
    Some(Recipe {
        habit,
        height: height * (1.0 + 0.1 * v),
        girth: girth * (1.0 - 0.05 * v),
        bole,
        reach: reach * (1.0 - 0.05 * v),
        leader: 0.525 * reach * (1.0 - 0.05 * v),
        axis: Vec3::Y,
        droop: if habit == Habit::Weeping { 1.0 } else { 0.2 },
        arms: 4,
        layers: 3,
        mass: MASS[plant as usize],
        clump: 0.42 * reach,
        slim: 1.0,
        bark,
        leaf,
        leaf_size,
        stem: linear(stem),
        leaves: leaves.map(linear),
        blush: None,
        flowers: flowers.map(linear),
        fruit: fruit.map(linear),
        snow,
        age: 1,
        seed: (plant as u32 + 1).wrapping_mul(0x9E37_79B9)
            ^ (variant as u32 + 1).wrapping_mul(0x85EB_CA6B),
    })
}
