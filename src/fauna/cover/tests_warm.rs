//! Tests of the warm-up of the coverings: the rigid speck must select the pipeline a real part
//! and a real trim select, so it must carry their vertex layout.

use bevy::mesh::MeshVertexAttributeId;
use bevy::prelude::*;

use super::warm::part_triangle;
use crate::fauna::mesh::{fine_mesh, hide_meshes};
use crate::fauna::rig::planet;

/// Returns the vertex attributes of `mesh`, in the order the renderer lays them out.
fn layout(mesh: &Mesh) -> Vec<MeshVertexAttributeId> {
    mesh.attributes()
        .map(|(attribute, _)| attribute.id)
        .collect()
}

/// Every near part and every trim of the animals of the test planet has the vertex layout of the
/// rigid speck the warm-up draws the plain materials on.
#[test]
fn the_rigid_speck_has_the_layout_of_every_part_and_trim() {
    let (_, _, life) = planet(true);
    let life = life.expect("the test planet is alive");
    let speck = layout(&part_triangle());
    let mut seen = 0;
    for species in life.species.iter().filter(|s| !s.body.parts.is_empty()) {
        let parts = (0..species.body.parts.len()).filter_map(|part| fine_mesh(species, part));
        let cut = hide_meshes(species).unwrap_or_default();
        let trims = cut.trims.into_iter().map(|(_, mesh, _)| mesh);
        for mesh in parts.chain(trims) {
            assert_eq!(layout(&mesh), speck, "{}", species.name);
            seen += 1;
        }
    }
    assert!(seen > 0, "no part was drawn");
}
