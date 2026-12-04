//! Tests of the edges of the dug ground: along the footprint the bricks end on the cut line of the chunk
//! mesh, every 2 m vertex of it included, every cut cell has bricks over it, and a region border inside
//! the footprint is no seam.

use bevy::prelude::*;

use super::contour::Lattice;
use super::cut::cuts_cell;
use super::live::Live;
use super::mend::site_of;
use super::region::columns;
use super::rig::{drawn, dug, globe, hole, middle};
use super::store::Vox;
use super::tune::{BRICK, REGION};
use crate::universe::BodyId;
use crate::world::digs::Digs;

/// Returns the seam vertices of `lattices`.
fn seams(lattices: &[Lattice]) -> Vec<Vec3> {
    let seam = |lattice: &Lattice| {
        let on = lattice.at.iter().zip(&lattice.seam);
        on.filter(|(_, seam)| **seam)
            .map(|(at, _)| *at)
            .collect::<Vec<_>>()
    };
    lattices.iter().flat_map(seam).collect()
}

/// The seam lies on the cut line of the chunk mesh at lattice points, with a vertex on every 2 m vertex
/// of that line: the bricks end on the very edge the chunk triangles end on, kinks included, where a
/// seam vertex anywhere along a cell left a crack.
#[test]
fn the_seam_holds_every_vertex_of_the_cut_line() {
    let globe = globe();
    let (_, live) = dug(&globe, &Digs::default());
    let on = seams(&drawn(&live));
    assert!(!on.is_empty());
    let whole = |v: f32| (v - v.round()).abs() < 1e-4;
    assert!(on.iter().all(|at| whole(at.x) && whole(at.z)), "{on:?}");
    let (low, high) =
        columns(live.foot).fold((IVec2::MAX, IVec2::MIN), |(l, h), c| (l.min(c), h.max(c)));
    let (low, high) = (low * BRICK, (high + 1) * BRICK);
    let held = |x: i32, z: i32| {
        on.iter()
            .any(|at| (at.x - x as f32).abs() < 1e-4 && (at.z - z as f32).abs() < 1e-4)
    };
    for k in (low.x..=high.x).step_by(4) {
        assert!(held(k, low.y) && held(k, high.y), "2 m vertex at x {k}");
    }
    for k in (low.y..=high.y).step_by(4) {
        assert!(held(low.x, k) && held(high.x, k), "2 m vertex at z {k}");
    }
}

/// Every 2 m cell the chunk mesh leaves out has brick triangles over it.
#[test]
fn every_cut_cell_has_bricks_over_it() {
    let globe = globe();
    let (_, live) = dug(&globe, &Digs::default());
    let lattices = drawn(&live);
    let middles: Vec<Vec2> = lattices
        .iter()
        .flat_map(|lattice| {
            let at = |i: u32| lattice.at[i as usize].xz();
            lattice
                .tris
                .iter()
                .map(move |[a, b, c]| (at(*a) + at(*b) + at(*c)) / 3.0)
        })
        .collect();
    for (i, j) in (0..32).flat_map(|i| (0..32).map(move |j| (i, j))) {
        if !cuts_cell(live.foot, 2.0, (i, j)) {
            continue;
        }
        let low = Vec2::new(i as f32, j as f32) * 4.0;
        let over = |m: &Vec2| m.cmpge(low).all() && m.cmple(low + 4.0).all();
        assert!(middles.iter().any(over), "cell {i} {j} is cut and bare");
    }
}

/// A hole dug against the high x border of the middle region opens the region beside it too, and the
/// bricks of the middle region hang no seam on that border where the region beside draws the ground:
/// a seam there forced the surface up to the height field across the hole and drew a lip.
#[test]
fn a_region_border_inside_the_footprint_is_no_seam() {
    let globe = globe();
    let (key, body) = (middle(&globe), BodyId::default());
    let mut vox = Vox::default();
    let op = hole(&globe, key, (REGION - 6, 64), (2, 6));
    vox.carve(&globe, (body, key), op, &Digs::default())
        .expect("the middle region is far from every edge");
    let feet = vox.feet(body, key);
    let beside = feet[7];
    assert!(beside != 0, "the hole reaches the region beside");
    let region = vox.region(body, key).expect("the dig opened the region");
    let live = Live::warm(&globe, body, (region, feet), site_of(&globe, key));
    let shared = |z: f32| {
        let inside = |c: IVec2| ((c.y * BRICK) as f32) < z && z < ((c.y + 1) * BRICK) as f32;
        columns(beside).any(|c| c.x == 0 && inside(c))
    };
    let on = seams(&drawn(&live));
    let lip: Vec<&Vec3> = on
        .iter()
        .filter(|at| (at.x - REGION as f32).abs() < 1e-4 && shared(at.z))
        .collect();
    assert!(lip.is_empty(), "{lip:?}");
}
