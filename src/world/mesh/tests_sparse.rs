//! Tests of the cells of coarse nodes: the 8 m grid at the leaves, then as many cells as keep the
//! height error of a node under one pixel, at every level, far nodes included.

use super::GRID_POINTS;
use super::node::node_cells;
use super::tune::{FIELD, NEAREST, NODE_CELL, ROUGHNESS, ROWS};
use crate::world::CHUNK_SIZE;

/// The leaves and the level over them keep the 8 m grid of a far detail chunk, and from two levels
/// up every node, however far, gets the 32 cells per side that keep its error under one pixel: the
/// far nodes no longer drop to 16 and 8 cells, which drew hills and ranges as straight facets.
#[test]
fn every_coarse_level_gets_the_cells_the_screen_asks_for() {
    let full = GRID_POINTS - 1;
    assert_eq!(node_cells(0), full / 4);
    assert_eq!(node_cells(1), full / 2);
    assert!((2..=20).all(|above| node_cells(above) == full));
    let cells: Vec<usize> = (0..=20).map(node_cells).collect();
    assert!(cells.windows(2).all(|pair| pair[1] >= pair[0]));
    assert!(cells.iter().all(|n| n.is_power_of_two()));
}

/// At every level the cells are no narrower than the 8 m grid, and wherever the cells are wider than
/// that grid, the error of a cell, seen from the nearest a node comes, stays within one pixel of the
/// 720 rows. The leaves and the level over them are capped by the grid: the detail chunks draw finer.
#[test]
fn a_node_misses_the_ground_by_a_pixel_at_most() {
    for above in 0..=20u8 {
        let n = node_cells(above) as f32;
        let wide = CHUNK_SIZE * (1u64 << above) as f32;
        assert!(
            wide / n >= NODE_CELL - 1e-3,
            "{above}: {} m cells",
            wide / n
        );
        let pixel = wide * NEAREST * 2.0 * (FIELD * 0.5).tan() / ROWS;
        let error = ROUGHNESS * wide / n / pixel;
        let capped = wide / n <= NODE_CELL + 1e-3;
        assert!(capped || error <= 1.0, "{above}: {error} px");
    }
}
