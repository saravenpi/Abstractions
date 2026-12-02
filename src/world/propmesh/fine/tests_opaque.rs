//! Checks that no near plant carries a vertex alpha under 1: the main pass multiplies it into the alpha the
//! leaves are cut at, while the shadow pass reads the texture alone, so a lower one would thin the leaves.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::grow;
use super::tests::recipes;

/// Every corner of the wood and of the leaves of every near plant is opaque, in the sheet and in its mesh.
#[test]
fn every_leaf_corner_is_opaque() {
    for recipe in recipes() {
        let fine = grow(recipe);
        for sheet in [fine.wood, fine.leaf] {
            assert!(sheet.colours.iter().all(|c| c[3] == 1.0));
            let mesh = sheet.into_mesh();
            let Some(VertexAttributeValues::Float32x4(colours)) =
                mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("a near mesh carries its colours as four floats");
            };
            assert!(colours.iter().all(|c| c[3] == 1.0));
        }
    }
}
