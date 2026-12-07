//! Unit tests for deterministic cave planning, walkable slopes, ceiling clearance, portal hole
//! carving, and merged cave shell geometry.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::mesh::build_cave_shell;
use super::mouth::rim;
use super::ore::Ores;
use super::plan::{CavePlan, build_plan, portal_in_cell};
use super::ring::RING_SIDES;
use super::shape::Shape;
use super::station::stations;
use crate::world::mesh::{Frame, GRID_POINTS, Lod, chunk_heights, chunk_mesh};
use crate::world::{CHUNK_SIZE, Terrain};

/// Finds a deterministic cave plan on `terrain` by scanning nearby 320 m cells.
fn first_cave(terrain: &Terrain) -> CavePlan {
    for cx in -6..=6 {
        for cz in -6..=6 {
            if let Some(portal) = portal_in_cell(terrain, IVec2::new(cx, cz)) {
                return build_plan(terrain, portal);
            }
        }
    }
    panic!("expected at least one cave within scanned dry land cells");
}

/// Same terrain seed produces identical cave portal, kind, mouth, biome, spine, and alcove geometry,
/// with as many alcoves as the shape of its kind allows: all of them on a spine long enough to hold
/// their openings, each leaving from a node with a node either side, two to four nodes long.
#[test]
fn deterministic_generation() {
    let a = first_cave(&Terrain::new(42));
    let b = first_cave(&Terrain::new(42));
    assert_eq!(a, b);
    assert!(a.entry_radius >= 3.6 && a.entry_radius <= 5.2);
    let (fewest, more) = Shape::of(a.kind).alcoves;
    let count = a.alcoves.len() as u32;
    assert!(count <= fewest + more, "{count} alcoves");
    assert!(count >= fewest || a.main_spine.len() < 7, "{count} alcoves");
    for alcove in &a.alcoves {
        assert!(alcove.from >= 2 && alcove.from + 2 < a.main_spine.len());
        assert!((2..=4).contains(&alcove.spine.len()));
    }
}

/// Every tunnel and alcove segment stays within walkable slope limits (<= 28 degrees).
#[test]
fn walkable_slopes_under_limit() {
    let plan = first_cave(&Terrain::new(42));
    let max_rad = 28.0_f32.to_radians();
    let check = |spine: &[super::plan::SpineNode]| {
        for pair in spine.windows(2) {
            let delta = pair[1].pos - pair[0].pos;
            let horiz = Vec2::new(delta.x, delta.z).length().max(1e-4);
            let angle = (delta.y.abs() / horiz).atan();
            assert!(
                angle <= max_rad,
                "slope {:.1} deg exceeded 28 deg",
                angle.to_degrees()
            );
        }
    };
    check(&plan.main_spine);
    for alcove in &plan.alcoves {
        check(&alcove.spine);
    }
}

/// Cave ceilings past the entrance collar, and every alcove ceiling, stay strictly below surface
/// height minus 2.5 m.
#[test]
fn ceiling_clearance_below_surface() {
    let terrain = Terrain::new(42);
    let plan = first_cave(&terrain);
    let alcoves = plan.alcoves.iter().flat_map(|alcove| alcove.spine.iter());
    for node in plan.main_spine.iter().skip(2).chain(alcoves) {
        let surf = terrain.height(plan.entry_xz.x + node.pos.x, plan.entry_xz.y + node.pos.z);
        let ceil = node.pos.y + node.ry;
        assert!(
            ceil < surf - 2.49,
            "ceiling {ceil} too close to surface {surf}"
        );
    }
}

/// Surface portal carving removes triangles inside the cave mouth on `Lod::Near` only.
#[test]
fn portal_hole_removes_surface_triangles() {
    let terrain = Terrain::new(42);
    let plan = first_cave(&terrain);
    let coord = (plan.entry_xz / CHUNK_SIZE).floor().as_ivec2();
    let full = chunk_heights(&terrain, coord, 1);
    let near = chunk_mesh(&terrain, coord, &full, Lod::Near);
    let n = GRID_POINTS - 1;
    let full = (n * n * 2 + n * 8) * 3;
    let corners = |mesh: &Mesh| mesh.indices().map_or(0, |indices| indices.len());
    assert!(
        corners(&near) < full,
        "expected portal hole to remove triangles: {} vs {}",
        corners(&near),
        full
    );
    let mid_h = chunk_heights(&terrain, coord, Lod::Mid.stride());
    let mid = chunk_mesh(&terrain, coord, &mid_h, Lod::Mid);
    let nm = n / Lod::Mid.stride();
    assert_eq!(corners(&mid), (nm * nm * 2 + nm * 8) * 3);
}

/// Returns the centre of the ring of the main tube of `plan` nearest `p`.
fn axis(plan: &CavePlan, p: Vec3) -> Vec3 {
    let rings = stations(&plan.main_spine);
    let far = |ring: &Vec3| ring.distance(p);
    let centres = rings.iter().map(|ring| ring.node.pos);
    centres
        .min_by(|a, b| far(a).total_cmp(&far(b)))
        .expect("a ring")
}

/// The merged cave shell has finite vertices and unit normals, flat ones, one for each triangle, and
/// those of the walls of its main tube, its first triangles, point into the tube.
#[test]
fn merged_cave_shell_has_finite_vertices_and_inward_normals() {
    let terrain = Terrain::new(42);
    let plan = first_cave(&terrain);
    let frame = Frame::at(&terrain, plan.entry_xz);
    let lip = rim(&terrain, &plan, &frame);
    let shell = build_cave_shell(&plan, &lip, &Ores::new(&terrain, &frame));
    let mesh = shell.mesh;
    let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("missing positions");
    };
    let Some(VertexAttributeValues::Float32x3(norm)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        panic!("missing normals");
    };
    assert!(pos.len() >= 900, "too few shell vertices: {}", pos.len());
    assert!(pos.iter().all(|p| p.iter().all(|v| v.is_finite())));
    assert!(norm.iter().all(|n| Vec3::from(*n).length() > 0.9));
    assert!(norm.chunks(3).all(|n| n[0] == n[1] && n[1] == n[2]));
    let total = (stations(&plan.main_spine).len() - 1) * RING_SIDES * 2;
    let inward = (0..total)
        .filter(|t| {
            let mid = (0..3).map(|k| Vec3::from(pos[t * 3 + k])).sum::<Vec3>() / 3.0;
            Vec3::from(norm[t * 3]).dot(axis(&plan, mid) - mid) > 0.0
        })
        .count();
    assert!(
        inward * 20 >= total * 19,
        "inward normals: {inward}/{total}"
    );
}
