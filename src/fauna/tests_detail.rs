//! Tests of the near looks: an animal trades its plain meshes for its near skins inside its near
//! distance and back past the slack, and a near mesh carries what the covering materials read.

use bevy::mesh::{MeshVertexAttribute, VertexAttributeValues};
use bevy::prelude::*;

use super::detail::turns;
use super::mesh::fine_mesh;
use super::rig::planet;
use super::tune::{FINE_NEAR, FINE_PER_LENGTH, FINE_SLACK};

#[test]
fn an_animal_turns_fine_inside_its_near_distance_and_plain_past_the_slack() {
    let near = f64::from(FINE_NEAR + FINE_PER_LENGTH);
    assert_eq!(turns(near - 1.0, 1.0, false), Some(true));
    assert_eq!(turns(near - 1.0, 1.0, true), None);
    assert_eq!(turns(near + 1.0, 1.0, false), None);
    assert_eq!(turns(near + 1.0, 1.0, true), None, "inside the slack");
    let gone = near * f64::from(FINE_SLACK) + 1.0;
    assert_eq!(turns(gone, 1.0, true), Some(false));
    assert_eq!(turns(gone, 1.0, false), None);
    assert_eq!(turns(gone, 20.0, false), Some(true), "a giant from farther");
}

/// Returns the number of entries of `attribute` of `mesh`, 0 without it.
fn count(mesh: &Mesh, attribute: MeshVertexAttribute) -> usize {
    mesh.attribute(attribute)
        .map_or(0, VertexAttributeValues::len)
}

#[test]
fn a_near_mesh_carries_normals_hide_coordinates_tangents_and_colours() {
    let (_, _, life) = planet(true);
    let life = life.expect("the test planet is alive");
    let mut made = 0;
    for species in life.species.iter().filter(|s| !s.body.parts.is_empty()) {
        for part in 0..species.body.parts.len() {
            let Some(mesh) = fine_mesh(species, part) else {
                continue;
            };
            let corners = mesh.count_vertices();
            assert!(corners > 0, "{} part {part}", species.name);
            for attribute in [
                Mesh::ATTRIBUTE_NORMAL,
                Mesh::ATTRIBUTE_UV_0,
                Mesh::ATTRIBUTE_TANGENT,
                Mesh::ATTRIBUTE_COLOR,
            ] {
                assert_eq!(count(&mesh, attribute), corners, "{}", species.name);
            }
            made += 1;
        }
    }
    assert!(made > 0, "no near mesh was made");
}
