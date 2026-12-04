//! Tests of the undug top of the dug ground: it lies in the planes of the 2 m triangles of the chunk mesh,
//! takes the colour the chunk mesh gives each of them, and a crater floor keeps that colour.

use bevy::prelude::*;

use super::base::Base;
use super::brick::matter;
use super::paint::leaf;
use super::rig::{drawn, dug, globe, middle};
use super::tune::{CELL, PAD};
use crate::universe::BodyId;
use crate::world::colormap;
use crate::world::digs::{DigStamp, Digs};
use crate::world::mesh::{chunk_colours, chunk_heights};

/// Returns the upward unit normal of the triangle over `a`, `b` and `c`.
fn up(a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let n = (b - a).cross(c - a).normalize();
    n * n.y.signum()
}

/// Returns the upward unit normal, in cells, of the 2 m triangle of `base` under `(x, z)` cells.
fn plane(base: &Base, x: f32, z: f32) -> Vec3 {
    let (i, j) = ((x / 4.0).floor(), (z / 4.0).floor());
    let half = (x / 4.0 - i) + (z / 4.0 - j) > 1.0;
    let corners = match half {
        false => [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0)],
        true => [(1.0, 0.0), (0.0, 1.0), (1.0, 1.0)],
    };
    let [a, b, c] = corners.map(|(u, v)| {
        let (x, z) = ((i + u) * 4.0, (j + v) * 4.0);
        Vec3::new(x, base.floor(x, z), z)
    });
    up(a, b, c)
}

/// Every triangle of the dug region well away from the hole lies in the plane of the 2 m triangle under
/// it, so it takes the light that triangle of the chunk mesh takes: vertices placed by the planes of
/// their crossings drew pale facets across the folds of the height field.
#[test]
fn the_undug_top_lies_in_the_planes_of_the_2m_triangles() {
    let globe = globe();
    let (_, live) = dug(&globe, &Digs::default());
    let far = (6 + PAD + 4) as f32;
    let mut checked = 0;
    for lattice in drawn(&live) {
        for tri in &lattice.tris {
            let [a, b, c] = tri.map(|i| lattice.at[i as usize]);
            let middle = (a + b + c) / 3.0;
            if middle.xz().distance(Vec2::splat(64.0)) < far {
                continue;
            }
            let (face, ground) = (up(a, b, c), plane(&live.base, middle.x, middle.z));
            assert!(
                face.distance(ground) < 1e-3,
                "{middle} faces {face}, not {ground}"
            );
            checked += 1;
        }
    }
    assert!(checked > 0);
}

/// The top of every 2 m triangle is painted with the colour the finest chunk mesh gives that triangle,
/// its biome dither and tone included: a colour per cell drew pale triangles beside the chunk ones.
#[test]
fn the_top_takes_the_colour_of_each_chunk_triangle() {
    let globe = globe();
    let key = middle(&globe);
    let base = Base::of(&globe, key, &[]);
    let (view, coord) = leaf(&globe, key);
    let colours = chunk_colours(&view, coord, &chunk_heights(&view, coord, 1));
    for (k, pair) in colours.iter().enumerate() {
        let (i, j) = ((k / 32) as f32, (k % 32) as f32);
        for (half, third) in [(0, 1.0 / 3.0), (1, 2.0 / 3.0)] {
            let (x, z) = ((i + third) * 4.0, (j + third) * 4.0);
            let painted = base.colour(matter::TOP, x, z);
            assert_eq!(
                painted,
                colormap::uv(pair[half]),
                "cell {i} {j} half {half}"
            );
        }
    }
}

/// Solid ground just under the floor of a crater two metres deep keeps the colour of the top, as the
/// chunk mesh draws that floor: measured from the original ground it was soil or stone, a flat dark
/// patch where the region met the crater.
#[test]
fn a_crater_floor_keeps_the_colour_of_the_top() {
    let globe = globe();
    let key = middle(&globe);
    let way = super::key::dir(key, globe.leaf_level(), 64.0, 64.0);
    let crater = DigStamp {
        planet: BodyId::default(),
        dir: way.to_array(),
        radius: 8.0,
        depth: 2.0,
    };
    let base = Base::of(&globe, key, &[crater]);
    let floor = base.floor(64.0, 64.0);
    let under = IVec3::new(64, (floor - 0.5).round() as i32, 64);
    assert!(floor * CELL < Base::of(&globe, key, &[]).floor(64.0, 64.0) * CELL - 1.0);
    assert_eq!(base.sample(under).1, matter::TOP);
}
