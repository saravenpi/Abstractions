//! Tests of how dug ground is drawn: as the terrain is, with the vertex layout of a plain terrain mesh,
//! shared vertices, smooth normals, and the colour and strata of each vertex's own material.

use std::collections::HashSet;

use bevy::mesh::{MeshVertexAttributeId, VertexAttributeValues};
use bevy::prelude::*;

use super::embed::Shape;
use super::lit::meshed;
use super::region::holds;
use super::rig::{dug, globe};
use crate::world::digs::Digs;
use crate::world::ground::ATTRIBUTE_STRATA;
use crate::world::mesh::{TERRAIN, warm_samples};

/// Returns the shape of every brick the region of the test hole draws.
fn shapes() -> Vec<Shape> {
    let (_, live) = dug(&globe(), &Digs::default());
    let held = live
        .bricks
        .keys()
        .filter(|brick| holds(live.foot, brick.xz()));
    held.filter_map(|brick| meshed(&live.view(*brick), &live.site, *brick))
        .collect()
}

/// Returns the ids of the vertex attributes of `mesh`, in order.
fn layout(mesh: &Mesh) -> Vec<MeshVertexAttributeId> {
    mesh.attributes()
        .map(|(attribute, _)| attribute.id)
        .collect()
}

/// Returns the values of the four-float attribute `id` of `mesh`.
fn quads(mesh: &Mesh, id: impl Into<MeshVertexAttributeId>) -> Vec<[f32; 4]> {
    match mesh.attribute(id) {
        Some(VertexAttributeValues::Float32x4(values)) => values.clone(),
        _ => Vec::new(),
    }
}

/// Dug ground has the vertex layout of the plain terrain mesh the warm-up draws behind the boot screen,
/// so its pipeline is never first compiled in play, and it is indexed over shared vertices: no facet.
#[test]
fn dug_ground_is_drawn_as_plain_terrain() {
    let plain = layout(&warm_samples()[0]);
    let shapes = shapes();
    assert!(!shapes.is_empty(), "the hole draws nothing");
    let (mut corners, mut used) = (0, 0);
    for shape in &shapes {
        assert_eq!(layout(&shape.mesh), plain);
        let indices: Vec<usize> = shape
            .mesh
            .indices()
            .map_or(Vec::new(), |i| i.iter().collect());
        corners += indices.len();
        used += indices.iter().collect::<HashSet<_>>().len();
    }
    assert!(
        used * 2 < corners,
        "few corners share a vertex: {used} of {corners}"
    );
}

/// Every vertex of dug ground carries the alpha of land and a unit normal, and some of it, the stone the
/// hole lays bare, is drawn all rock.
#[test]
fn dug_ground_carries_the_terrain_vertex() {
    let (mut normals, mut rock) = (0, 0);
    for shape in shapes() {
        for colour in quads(&shape.mesh, Mesh::ATTRIBUTE_COLOR) {
            assert_eq!(colour[3], TERRAIN, "not land");
        }
        if let Some(VertexAttributeValues::Float32x3(all)) =
            shape.mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        {
            for normal in all {
                assert!((Vec3::from_array(*normal).length() - 1.0).abs() < 1e-3);
                normals += 1;
            }
        }
        let strata = quads(&shape.mesh, ATTRIBUTE_STRATA);
        rock += strata
            .iter()
            .filter(|s| **s == [1.0, 0.0, 0.0, 0.0])
            .count();
    }
    assert!(normals > 0, "no normal");
    assert!(rock > 0, "the hole lays no stone bare");
}
