//! How old and how tall a new plant stands: grown plants fill the land, old ones and a few giants stand among
//! them, saplings fill the gaps, and a tree in a forest reaches higher than one in the open, as far as the
//! water its wood can lift lets it.

use rand::RngExt;
use rand_chacha::ChaCha8Rng;

use super::forest::Forest;
use super::grow::Grower;
use super::tune::{AGE_SHARE, AGE_SIZE, CEILING, GIANT, REACH_UP};
use crate::life::Habitat;
use crate::life::flora::KELP;
use crate::world::propmesh::grown::AGES;

/// The tree architecture: trunk and branches.
const TREE: u8 = 0;

/// The age of an old plant.
const OLD: usize = 2;

/// Surface gravity of Earth in metres per second squared, the gravity [`CEILING`] is for.
const EARTH_G: f32 = 9.81;

/// Returns the age of a new plant drawn from `rng`, by the share of each age.
pub fn age(rng: &mut ChaCha8Rng) -> usize {
    let mut roll: f32 = rng.random();
    AGE_SHARE
        .iter()
        .position(|&share| {
            roll -= share;
            roll < 0.0
        })
        .unwrap_or(AGES - 1)
}

/// Returns the tallest a tree may stand in metres under `gravity` metres per second squared.
pub fn ceiling(gravity: f32) -> f32 {
    CEILING * EARTH_G / gravity.max(0.1)
}

/// Returns the height in metres of a new tree of species `g` at `age` in `forest`, drawn from `rng`, under
/// the gravity `gravity`: its size for its age, a giant now and then among the old, taller in a closed
/// forest and as its kind of forest grows, and never past the ceiling of its world.
fn tree(g: &Grower, rng: &mut ChaCha8Rng, (age, forest): (usize, &Forest), gravity: f32) -> f32 {
    let (low, high) = AGE_SIZE[age];
    let mut size = rng.random_range(low..high);
    if age == OLD && rng.random::<f32>() < GIANT.0 {
        size = rng.random_range(high..GIANT.1);
    }
    let stand = (REACH_UP.0 + REACH_UP.1 * forest.density) * forest.wood.stature();
    (g.height * size * stand).min(ceiling(gravity))
}

/// Returns the scale of a plant of species `g` at `age` in `forest` planted `depth` metres under the liquid
/// (negative on land) of a world of `gravity`, or nothing when it would break the surface. A plant of the
/// shore stands in the shallows with its crown above the water, as a mangrove or a reed does. Kelp stops one
/// to two metres under it; a tree grows by [`tree`], and every other plant by its age alone.
pub fn scale(
    g: &Grower,
    rng: &mut ChaCha8Rng,
    (depth, gravity): (f32, f32),
    (age, forest): (usize, &Forest),
) -> Option<f32> {
    let reference = g.habit.reference;
    let s = match g.arch {
        KELP => (depth - 1.0 - rng.random_range(0.0..1.5)).max(1.5) / reference,
        TREE => tree(g, rng, (age, forest), gravity) / reference,
        _ => {
            let (low, high) = AGE_SIZE[age];
            g.height / reference * rng.random_range(low..high)
        }
    };
    let emergent = g.habitat == Habitat::Shore;
    (depth < 0.0 || emergent || s * reference < depth - 0.5).then_some(s)
}
