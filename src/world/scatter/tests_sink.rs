//! Tests of how deep standing props sit: a tree never floats over the coarser meshes its chunk is drawn with
//! farther off, and never sinks deeper than it must.

use super::relief::Relief;
use super::spacing::rock;
use super::tune::SINK;
use super::zones::tiles;
use super::*;
use crate::world::mesh::{GRID_STEP, Lod};
use crate::world::propmesh::{BIG, foot};

/// On a 3,000 m and a 40,000 m globe every big prop that stands on dry land lies at or under the meshes of
/// its chunk drawn on every second and every fourth vertex, unless that would sink it past [`SINK`] times its
/// scale, and never deeper than the lowest of them or the lowest ground under its feet.
#[test]
fn standing_props_never_float_over_coarse_meshes() {
    let mut seen = 0;
    for (_, tile) in tiles(15, 3) {
        let heights = chunk_heights(&tile.terrain, tile.coord, 1);
        let relief = Relief::new(tile.coord, &heights);
        let props = scatter_over(&tile.terrain, tile.coord, &heights).props;
        let standing = props
            .iter()
            .filter(|p| (p.plant as usize) < BIG && !rock(p.plant) && p.pos.y > 0.0);
        for p in standing {
            let w = chunk_center(tile.coord) + p.pos.xz();
            let fine = relief.at(w).0;
            let strides = [Lod::Mid.stride(), Lod::Far.stride()];
            let low = strides
                .map(|s| relief.drawn(w, s))
                .into_iter()
                .fold(fine, f32::min);
            let deepest = fine - SINK * p.scale.min(1.0);
            assert!(p.pos.y <= low.max(deepest) + 1e-3, "{:?} floats", p.plant);
            let feet = foot(p.plant as usize, p.variant) * p.scale;
            let under = relief.under(w, feet.x) - feet.y;
            let least = low.max(deepest).min(under).max(deepest);
            assert!(p.pos.y >= least - 1e-3, "{:?} sinks", p.plant);
            seen += 1;
        }
    }
    assert!(seen > 30, "only {seen} standing props checked");
}

/// The mesh drawn on every vertex is the finest mesh itself, and a coarser one passes through its own
/// vertices.
#[test]
fn coarse_meshes_pass_through_their_vertices() {
    let (_, tile) = tiles(15, 1).into_iter().next().expect("a chunk with land");
    let heights = chunk_heights(&tile.terrain, tile.coord, 1);
    let relief = Relief::new(tile.coord, &heights);
    let corner = tile.coord.as_vec2() * CHUNK_SIZE;
    for (i, j) in [(4, 8), (12, 20), (28, 4)] {
        let w = corner + Vec2::new(i as f32, j as f32) * GRID_STEP;
        let inside = w + Vec2::new(0.3, 0.6);
        assert!((relief.drawn(inside, 1) - relief.at(inside).0).abs() < 1e-3);
        assert!((relief.drawn(w, Lod::Far.stride()) - heights[i][j]).abs() < 1e-3);
    }
}
