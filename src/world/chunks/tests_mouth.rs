//! Tests of the chunk of a cave mouth: within the reach of its cave it is drawn on the finest grid,
//! the only one its hole is cut in, so no drawn ground closes the mouth the collider leaves open.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::work::{MOUTH_RINGS, built_level, mouth_level};
use crate::world::caves::CavePortal;
use crate::world::caves::plan::portal_in_cell;
use crate::world::mesh::{Frame, Lod, Rings, chunk_heights, chunk_mesh};
use crate::world::{CHUNK_SIZE, Terrain};

/// Metres inside the hole radius within which every place is inside the cut cells, whatever their
/// steps.
const WELL_INSIDE: f32 = 2.3;

/// Returns the first cave portals of `terrain`, at most four, found by scanning its 320 m cells.
fn portals(terrain: &Terrain) -> Vec<CavePortal> {
    let cells = (-8..=8).flat_map(|x| (-8..=8).map(move |z| IVec2::new(x, z)));
    let found: Vec<CavePortal> = cells
        .filter_map(|cell| portal_in_cell(terrain, cell))
        .take(4)
        .collect();
    assert!(!found.is_empty(), "no cave in the scanned cells");
    found
}

/// Returns true when the triangle `[a, b, c]`, seen from above, covers `p`. A skirt, which hangs
/// straight down, covers nothing.
fn holds([a, b, c]: [Vec2; 3], p: Vec2) -> bool {
    let whole = (b - a).perp_dot(c - a);
    let u = (b - p).perp_dot(c - p) / whole;
    let v = (c - p).perp_dot(a - p) / whole;
    whole.abs() > 1e-4 && u >= 0.0 && v >= 0.0 && u + v <= 1.0
}

/// Returns true when the mesh of the chunk of `portal` at level `lod` draws ground anywhere well
/// inside the hole of the mouth.
fn covered(terrain: &Terrain, portal: &CavePortal, lod: Lod) -> bool {
    let coord = (portal.entry_xz / CHUNK_SIZE).floor().as_ivec2();
    let mesh = chunk_mesh(
        terrain,
        coord,
        &chunk_heights(terrain, coord, lod.stride()),
        lod,
    );
    let chunk = Frame::at(terrain, (coord.as_vec2() + Vec2::splat(0.5)) * CHUNK_SIZE);
    let cave = Frame::at(terrain, portal.entry_xz);
    let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("missing positions");
    };
    let at = |p: &[f32; 3]| cave.local(chunk.origin + chunk.rot * Vec3::from(*p).as_dvec3());
    let flat: Vec<Vec2> = pos.iter().map(|p| at(p).xz()).collect();
    let order: Vec<usize> = mesh.indices().expect("an indexed mesh").iter().collect();
    let tris: Vec<[Vec2; 3]> = order
        .as_chunks::<3>()
        .0
        .iter()
        .map(|t| t.map(|k| flat[k]))
        .collect();
    let inside = portal.hole() - WELL_INSIDE;
    let grid = (-4..=4).flat_map(|x| (-4..=4).map(move |z| Vec2::new(x as f32, z as f32)));
    let mut spots = grid
        .map(|s| s * inside / 4.0)
        .filter(|s| s.length() < inside);
    spots.any(|p| tris.iter().any(|t| holds(*t, p)))
}

/// The chunk of a mouth draws the finest grid within the reach of its cave, one ring more once it
/// does, and a chunk with no mouth keeps its rings.
#[test]
fn a_mouth_chunk_keeps_the_finest_grid() {
    assert_eq!(mouth_level(true, Lod::Mid, MOUTH_RINGS), Some(Lod::Near));
    assert_eq!(mouth_level(true, Lod::Far, 0), Some(Lod::Near));
    assert_eq!(mouth_level(true, Lod::Mid, MOUTH_RINGS + 1), None);
    assert_eq!(
        mouth_level(true, Lod::Near, MOUTH_RINGS + 1),
        Some(Lod::Near)
    );
    assert_eq!(mouth_level(true, Lod::Near, MOUTH_RINGS + 2), None);
    assert_eq!(mouth_level(false, Lod::Mid, 0), None);
    assert_eq!(mouth_level(true, Lod::Near, i32::MAX), None);
}

/// At every ring its cave can be seen from, the chunk of a mouth is built on a grid that leaves the
/// hole open: no drawn ground closes the mouth that the ground collider leaves open. The rings ask
/// for the middle and the far grid from the second ring on, and both close the hole.
#[test]
fn no_drawn_ground_closes_a_mouth_its_cave_shows_from() {
    let terrain = Terrain::new(42);
    for portal in portals(&terrain) {
        let coord = (portal.entry_xz / CHUNK_SIZE).floor().as_ivec2();
        assert!(
            covered(&terrain, &portal, Lod::Mid),
            "the middle grid closes {:?}",
            portal.id
        );
        for rank in 0..=MOUTH_RINGS {
            let lod = built_level(&terrain, coord, (Rings::DEFAULT.lod(rank), rank));
            let shut = covered(&terrain, &portal, lod);
            assert!(
                !shut,
                "{lod:?} at ring {rank} closes the mouth of {:?}",
                portal.id
            );
        }
    }
}
