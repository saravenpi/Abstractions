//! Tests of the mineral nodes and of the marks of the stones: the node of every mineral, whole and broken, is
//! a closed solid within its size, its lump marked as host rock and its crystals as the mineral, a broken
//! node is lower, and the rocks of the land carry their marks through the merge into a chunk.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::tests_stones::open;
use super::{Plant, VARIANTS, big_mesh, cluster, merge_props};
use crate::world::ground::{ATTRIBUTE_STONE, ATTRIBUTE_STONE_AT};
use crate::world::rocks::Mineral;
use crate::world::scatter::Placement;
use crate::world::solids::tests::{triangles, volume};

/// Most triangles one node may have.
const BUDGET: usize = 720;

/// Most a node reaches out from its axis and up from the plane it grows from, at unit scale, in metres.
const REACH: [f32; 2] = [0.9, 1.35];

/// Returns the marks of `mesh`, none when it carries none.
fn marks(mesh: &Mesh) -> Vec<[u8; 4]> {
    match mesh.attribute(ATTRIBUTE_STONE) {
        Some(VertexAttributeValues::Unorm8x4(marks)) => marks.clone(),
        _ => Vec::new(),
    }
}

/// The node of every mineral, every variant, whole and broken, is watertight, wound outward, has no sliver
/// of a triangle, sinks into the rock it grows from, stays within [`REACH`] and [`BUDGET`].
#[test]
fn every_node_is_a_closed_solid_within_its_size() {
    for mineral in Mineral::ALL {
        for (variant, whole) in (0..VARIANTS).flat_map(|v| [(v, true), (v, false)]) {
            let tris = triangles(&cluster(mineral, variant, whole).into_mesh());
            let name = format!("{mineral:?} {variant} whole {whole}");
            assert_eq!(open(&tris), 0, "{name} has open edges");
            assert!(volume(&tris) > 0.005, "{name} is wound inside out");
            let thin = tris
                .iter()
                .filter(|[a, b, c]| (*b - *a).cross(*c - *a).length() < 1e-7);
            assert_eq!(thin.count(), 0, "{name} has slivers");
            let points = tris.iter().flatten();
            let low = points.clone().map(|p| p.y).fold(f32::MAX, f32::min);
            let top = points.clone().map(|p| p.y).fold(f32::MIN, f32::max);
            let reach = points.map(|p| p.xz().length()).fold(0.0, f32::max);
            assert!(low < -0.1, "{name} sits on the rock at {low}");
            assert!(
                top <= REACH[1] && reach <= REACH[0],
                "{name} reaches {reach} and {top}"
            );
            assert!(tris.len() <= BUDGET, "{name} has {} triangles", tris.len());
        }
    }
}

/// Every corner of a node names its mineral, the lump as host rock and the crystals as the mineral itself.
#[test]
fn a_node_marks_its_lump_and_its_crystals() {
    for mineral in Mineral::ALL {
        let all = marks(&cluster(mineral, 0, true).into_mesh());
        assert!(all.iter().all(|m| m[0] == mineral as u8 + 1), "{mineral:?}");
        let host = all.iter().filter(|m| m[1] == 0).count();
        assert!(
            host > 0 && host < all.len(),
            "{mineral:?}: {host} of {} host",
            all.len()
        );
    }
}

/// A broken node is lower than the whole one: its crystals snapped to stumps.
#[test]
fn a_broken_node_is_lower() {
    let top = |m: Mineral, whole| {
        let tris = triangles(&cluster(m, 1, whole).into_mesh());
        tris.iter().flatten().map(|p| p.y).fold(f32::MIN, f32::max)
    };
    for mineral in Mineral::ALL {
        assert!(top(mineral, false) < top(mineral, true), "{mineral:?}");
    }
}

/// A quartz rock of the land marks its crust as host rock and its prisms as quartz; a sandstone, which is no
/// mineral, and a tree carry no mark.
#[test]
fn the_rocks_of_the_land_carry_their_marks() {
    let quartz = marks(&big_mesh(Plant::Quartz as usize, 0));
    let id = Mineral::Quartz as u8 + 1;
    assert!(quartz.iter().all(|m| m[0] == id));
    assert!(quartz[..60].iter().all(|m| m[1] == 0) && quartz[60..].iter().all(|m| m[1] == 255));
    assert!(marks(&big_mesh(Plant::Sandstone as usize, 0)).is_empty());
    assert!(marks(&big_mesh(Plant::Oak as usize, 0)).is_empty());
}

/// The merged props of a chunk keep a mark for every corner, none on a tree, and read the pattern of a rock
/// at its own corners at its size, moved by where it stands.
#[test]
fn the_merge_keeps_the_marks() {
    let at = |plant, x: f32| Placement {
        pos: Vec3::new(x, 0.0, 0.0),
        yaw: 0.0,
        scale: 2.0,
        plant,
        variant: 0,
        lean: Vec2::ZERO,
    };
    let mesh = merge_props(&[at(Plant::Oak, 0.0), at(Plant::Quartz, 10.0)]);
    let all = marks(&mesh);
    assert_eq!(all.len(), mesh.count_vertices());
    let rock = marks(&big_mesh(Plant::Quartz as usize, 0)).len();
    let tree = all.len() - rock;
    assert!(all[..tree].iter().all(|m| m[0] == 0) && all[tree..].iter().all(|m| m[0] > 0));
    let (
        Some(VertexAttributeValues::Float32x3(places)),
        Some(VertexAttributeValues::Float32x3(own)),
    ) = (
        mesh.attribute(ATTRIBUTE_STONE_AT),
        big_mesh(Plant::Quartz as usize, 0)
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .cloned(),
    )
    else {
        panic!("the merged rock reads its pattern somewhere");
    };
    let first = Vec3::from(own[0]) * 2.0 + Vec3::new(10.0, 0.0, 0.0);
    assert!(Vec3::from(places[tree]).distance(first) < 1e-4);
}
