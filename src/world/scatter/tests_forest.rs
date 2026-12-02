//! Tests of the trees of forests: they keep room to walk between them, a chunk of forest keeps to its
//! budgets, trees stand at real heights, and the same planet always grows the same forest.

use super::tune::{FOREST_CAP, PASS, PROP_TRIS};
use super::woods::canopy_shade;
use super::zones::{Tile, Zone, chunks, hold, lush, spread};
use super::*;
use crate::life::flora::fixture::garden;
use crate::world::propmesh::grown::{look, tris};
use crate::world::props::footprint;
use bevy::math::DVec3;

/// Most triangles one grown plant of the big props has.
const ONE_PROP: usize = 330;

/// Returns true when `p` is a grown tree.
fn tree(p: &Placement) -> bool {
    look(p.variant).is_some_and(|l| l.dials.architecture == 0)
}

/// Returns the forest chunks of a lush home-like planet with trees: those the canopy shades over half.
fn forest_chunks() -> Vec<Tile> {
    let globe = lush(9.81, Some(garden(9, &[0, 1, 2], vec![])));
    let tiles = spread(&globe);
    tiles
        .into_iter()
        .filter(|t| canopy_shade(&t.terrain, chunk_center(t.coord)) > 0.5)
        .take(8)
        .collect()
}

/// Trees of a forest stand with at least the room to walk between their trunks, and a chunk of forest keeps
/// to its most props and to the triangles its plain meshes may cost.
#[test]
fn forest_trees_leave_room_and_chunks_keep_their_budget() {
    let _book = hold();
    let tiles = forest_chunks();
    assert!(!tiles.is_empty(), "no forest chunk");
    for tile in &tiles {
        let props = scatter_chunk(&tile.terrain, tile.coord).props;
        let share = (tile.area() / f64::from(CHUNK_SIZE * CHUNK_SIZE)) as f32;
        assert!(
            props.len() as f32 <= FOREST_CAP as f32 * share + 1.0,
            "{} props",
            props.len()
        );
        let cost: usize = props.iter().map(|p| tris(p.variant)).sum();
        assert!(
            cost as f32 <= PROP_TRIS as f32 * share + ONE_PROP as f32,
            "{cost} triangles"
        );
        let trees: Vec<(Placement, DVec3)> = props
            .iter()
            .filter(|p| tree(p))
            .map(|p| (*p, tile.planet(p.pos)))
            .collect();
        for (i, (a, at)) in trees.iter().enumerate() {
            for (b, bt) in &trees[i + 1..] {
                let bark = at.distance(*bt) as f32 - footprint(a) - footprint(b);
                assert!(bark >= PASS - 0.15, "{bark} m between two trunks");
            }
        }
    }
}

/// Returns the heights in metres of the grown trees on chunks of a home-like garden of `gravity`, sorted.
fn heights(gravity: f64) -> Vec<f32> {
    let reference = crate::world::propmesh::grown::habit(0).reference;
    let mut all: Vec<f32> = chunks(
        &lush(gravity, Some(garden(9, &[0], vec![]))),
        Zone::Centre,
        15,
        8,
    )
    .iter()
    .flat_map(|t| scatter_chunk(&t.terrain, t.coord).props)
    .filter(tree)
    .map(|p| p.scale * reference)
    .collect();
    all.sort_by(f32::total_cmp);
    all
}

/// On a world like Earth most trees are grown: the median stands over 8 m, more than four robots, and the
/// tallest tenth over 14 m, under the hydraulic ceiling; under twice the gravity they stand lower.
#[test]
fn trees_stand_tall_and_lower_under_gravity() {
    let _book = hold();
    let earth = heights(9.81);
    assert!(earth.len() > 20, "only {} trees", earth.len());
    let (median, tenth) = (earth[earth.len() / 2], earth[earth.len() * 9 / 10]);
    assert!(median >= 8.0, "median {median} m");
    assert!(tenth >= 14.0, "tallest tenth from {tenth} m");
    assert!(
        earth[earth.len() - 1] <= 120.0,
        "{} m",
        earth[earth.len() - 1]
    );
    let heavy = heights(2.0 * 9.81);
    assert!(
        heavy[heavy.len() / 2] < median,
        "{} m at 2 g",
        heavy[heavy.len() / 2]
    );
}

/// The same planet with trees always plants the same forest.
#[test]
fn same_forest_twice() {
    let _book = hold();
    let a = forest_chunks();
    let b = forest_chunks();
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(
            scatter_chunk(&x.terrain, x.coord),
            scatter_chunk(&y.terrain, y.coord)
        );
    }
}
