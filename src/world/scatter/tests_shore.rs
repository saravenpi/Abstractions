//! Tests of the plants of the shore: a mangrove stands in the shallows with its crown above the water, and
//! under a liquid a shore plant grows only near the surface of a real sea.

use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

use super::density::Density;
use super::forest::Forest;
use super::grow::Grower;
use super::pass::Ground;
use super::sow::gain;
use super::stature::scale;
use crate::life::{Habitat, Tolerance};
use crate::world::propmesh::grown::{AGES, KIN, habit};
use crate::world::{Biome, Surface};

/// Returns a tree species 8 m tall of `habitat`.
fn tree(habitat: Habitat) -> Grower {
    Grower {
        arch: 0,
        habitat,
        tolerance: Tolerance {
            cold: 200.0,
            heat: 330.0,
            dry: 0.0,
            wet: 1.0,
        },
        chance: 1.0,
        group: 0,
        share: 1.0,
        height: 8.0,
        habit: habit(0),
        niche: 0.5,
        looks: [[0; KIN]; AGES],
    }
}

/// A shore tree stands in 1.5 m of water, its crown above it, where a tree of the ground cannot.
#[test]
fn mangroves_stand_in_the_shallows() {
    let mut rng = ChaCha8Rng::seed_from_u64(3);
    let at = (1, &Forest::NONE);
    assert!(scale(&tree(Habitat::Shore), &mut rng, (1.5, 9.81), at).is_some());
    assert!(scale(&tree(Habitat::Ground), &mut rng, (1.5, 9.81), at).is_none());
}

/// Under the liquid a shore plant grows a metre under the surface of a sea, not deeper than the shore
/// reaches, and nowhere on a world without a sea.
#[test]
fn shore_plants_need_a_sea() {
    let d = Density {
        grove: 1.0,
        bloom: 1.0,
        patch: 1.0,
        forest: 1.0,
        edge: 1.0,
        vigor: 1.0,
        frozen: false,
    };
    let floor = Ground {
        height: -1.0,
        slope: 0.0,
        surface: Surface::Shallows,
        biome: Biome::Tropical,
    };
    let mangrove = tree(Habitat::Shore);
    assert!(gain(&mangrove, &floor, (-1.0, true), &d) > 0.0);
    assert_eq!(gain(&mangrove, &floor, (-3.0, true), &d), 0.0);
    assert_eq!(gain(&mangrove, &floor, (-1.0, false), &d), 0.0);
}
