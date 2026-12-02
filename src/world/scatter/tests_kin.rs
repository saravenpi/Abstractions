//! Tests of the variety of trees: each tree species is built as several individuals at every age, each from
//! its own seed, and every tree leans a few degrees its own way.

use std::collections::HashSet;

use super::grow::Flora;
use super::tune::LEAN;
use super::zones::{hold, lush, spread};
use super::*;
use crate::life::flora::fixture::garden;
use crate::world::propmesh::grown::{KIN, look};

/// Returns the flora and the scatter of the first few chunks with land of a lush planet with trees.
fn wooded() -> (Flora, Vec<Placement>) {
    let globe = lush(9.81, Some(garden(9, &[0, 2], vec![])));
    let tiles = spread(&globe);
    let first = tiles.first().expect("a chunk with land");
    let flora = Flora::of(&first.terrain, chunk_center(first.coord)).expect("a flora");
    let props = tiles.iter().take(12);
    let props = props.flat_map(|t| scatter_chunk(&t.terrain, t.coord).props);
    (flora, props.collect())
}

/// A tree species has [`KIN`] distinct individuals at every age, every other plant one; the individuals of
/// one age share their age and species and differ in their seed.
#[test]
fn trees_come_in_individuals() {
    let _book = hold();
    let (flora, _) = wooded();
    assert!(flora.growers.iter().any(|g| g.arch == 0), "no tree species");
    for g in &flora.growers {
        for kin in g.looks {
            let distinct: HashSet<u16> = kin.into_iter().collect();
            let want = if g.arch == 0 { KIN } else { 1 };
            assert_eq!(distinct.len(), want, "architecture {}", g.arch);
            let looks: Vec<_> = kin.iter().filter_map(|v| look(*v)).collect();
            let seeds: HashSet<u32> = looks.iter().map(|l| l.seed()).collect();
            assert_eq!(seeds.len(), want, "architecture {}", g.arch);
        }
    }
}

/// Every grown tree leans 1 to 3 degrees off the vertical, and the trees do not all lean the same way.
#[test]
fn trees_lean_each_their_own_way() {
    let _book = hold();
    let (_, props) = wooded();
    let trees: Vec<Vec2> = props
        .iter()
        .filter(|p| look(p.variant).is_some_and(|l| l.dials.architecture == 0))
        .map(|p| p.lean)
        .collect();
    assert!(trees.len() > 5, "only {} trees", trees.len());
    for lean in &trees {
        let tilt = lean.length();
        assert!(tilt >= LEAN.0 - 1e-4 && tilt <= LEAN.1 + 1e-4, "{lean}");
    }
    let mean = trees.iter().sum::<Vec2>() / trees.len() as f32;
    assert!(mean.length() < 0.8 * LEAN.1, "all lean towards {mean}");
}
