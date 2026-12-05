//! Tests of the seam: the chunk mesh is cut on the brick columns of the footprint, it stands on the heights
//! the region starts from, and the region surface meets it all along the cut.

use bevy::prelude::*;

use super::contour::contour;
use super::cut::cuts_cell;
use super::region::columns;
use super::rig::{dug, globe, middle};
use super::tune::{BRICK, CELL};
use crate::world::digs::Digs;
use crate::world::mesh::{chunk_heights, leaf_coord};
use crate::world::{CHUNK_SIZE, Terrain};

/// Returns the seam vertices of every brick of the hole the rig digs, with the footprint it opened.
fn seam() -> (Vec<Vec3>, u64, Vec<Vec<f32>>, Vec<f32>) {
    let globe = globe();
    let (_, live) = dug(&globe, &Digs::default());
    let mut on = Vec::new();
    for brick in live.bricks.keys() {
        let lattice = contour(&live.view(*brick), *brick);
        on.extend(
            lattice
                .at
                .iter()
                .zip(&lattice.seam)
                .filter(|(_, seam)| **seam)
                .map(|(at, _)| *at),
        );
    }
    assert!(
        on.iter()
            .all(|at| (at.y - live.base.floor(at.x, at.z)).abs() < 1e-4)
    );
    let id = middle(&globe).id(globe.leaf_level());
    let face = Terrain::on(globe.clone(), globe.face_chart(id.face));
    let view = face.home(leaf_coord(&face, id), CHUNK_SIZE).view;
    let drawn = chunk_heights(&view, leaf_coord(&view, id), 1);
    let land = (0..=32).flat_map(|i| (0..=32).map(move |j| (i, j)));
    let land = land
        .map(|(i, j)| live.base.floor((i * 4) as f32, (j * 4) as f32) * CELL)
        .collect();
    (on, live.foot, drawn, land)
}

/// Asserts that the cells of the finest chunk mesh cut by footprint `foot` are those whose middle lies
/// between lattice points `low` and `high`.
fn cut_on_columns(foot: u64, (low, high): (Vec2, Vec2)) {
    for (i, j) in (0..32).flat_map(|i| (0..32).map(move |j| (i, j))) {
        let middle = Vec2::new(i as f32 + 0.5, j as f32 + 0.5) * 4.0;
        let inside = middle.cmpgt(low).all() && middle.cmplt(high).all();
        assert_eq!(cuts_cell(foot, 2.0, (i, j)), inside, "cell {i} {j}");
    }
}

/// The finest chunk mesh is cut on whole brick columns, the region starts from the heights that mesh
/// draws, and along each side of the cut a seam vertex lies on the cut line at every cell.
#[test]
fn seam_has_no_gap() {
    let (on, foot, drawn, land) = seam();
    let (low, high) =
        columns(foot).fold((IVec2::MAX, IVec2::MIN), |(l, h), c| (l.min(c), h.max(c)));
    let (low, high) = ((low * BRICK).as_vec2(), ((high + 1) * BRICK).as_vec2());
    cut_on_columns(foot, (low, high));
    for (k, height) in land.iter().enumerate() {
        assert!((drawn[k / 33][k % 33] - height).abs() < 1e-3, "vertex {k}");
    }
    assert!(!on.is_empty());
    let near = |at: &Vec3, (x, z): (f32, f32)| (at.x - x).abs() <= 1.0 && (at.z - z).abs() <= 1.0;
    let on_x = |x: f32, z: f32| {
        on.iter()
            .any(|at| (at.x - x).abs() < 1e-4 && near(at, (x, z)))
    };
    let on_z = |z: f32, x: f32| {
        on.iter()
            .any(|at| (at.z - z).abs() < 1e-4 && near(at, (x, z)))
    };
    for along in (low.x as i32 + 1)..(high.x as i32) {
        let along = along as f32;
        assert!(
            on_x(low.x, along) && on_x(high.x, along),
            "x side at {along}"
        );
        assert!(
            on_z(low.y, along) && on_z(high.y, along),
            "z side at {along}"
        );
    }
}
