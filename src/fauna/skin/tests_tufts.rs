//! Tests of the shells of fur: they stand over the hide layer by layer, each point lifted off the
//! hide by no more than the length of the fur, and carry the height of their shell.

use bevy::math::Vec3;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::Mesh;

use super::lay::Lay;
use super::tests_lay::bodied;
use super::tufts::{height, tuft_mesh};
use super::tune::{PILE, SHELLS};
use crate::life::body::fine::Cover;
use crate::life::body::hide::{Grain, Hide, grow};

/// Returns the points of the shells of `mesh` and the alpha of their colours.
fn shells(mesh: &Mesh) -> (Vec<Vec3>, Vec<f32>) {
    let Some(VertexAttributeValues::Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("the shells have no points");
    };
    let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        panic!("the shells have no colours");
    };
    let points = points.iter().map(|p| Vec3::from_array(*p));
    (points.collect(), colours.iter().map(|c| c[3]).collect())
}

/// Checks that the shells of `hide` by `lay` stand over it, layer by layer, within the length of
/// the longest fur.
fn stands(hide: &Hide, lay: &Lay) {
    let count = hide.points.len();
    let mesh = tuft_mesh(hide, lay).expect("a hide has joints");
    assert!(mesh.skinned_mesh_bounds().is_some());
    let (points, alphas) = shells(&mesh);
    assert_eq!(points.len(), SHELLS * count);
    let longest = lay.longest.min(2.0 * PILE * lay.feature);
    assert!(longest <= 0.06, "fur of {longest} m");
    for (i, (point, alpha)) in points.iter().zip(alphas).enumerate() {
        assert_eq!(alpha, height(i / count));
        let lifted = (*point - hide.points[i % count]).dot(hide.normals[i % count]);
        assert!(lifted > 0.0 && lifted <= longest, "point {i}: {lifted} m");
    }
}

#[test]
fn the_shells_of_fur_stand_over_the_hide_layer_by_layer() {
    let mut checked = 0;
    for species in bodied() {
        if let Some(hide) = grow(&species, Grain::Near, 0) {
            stands(&hide, &Lay::of(&species.body, Cover::Fur));
            checked += 1;
        }
    }
    assert!(checked > 0, "no species of the test planet grows a hide");
    assert_eq!(height(SHELLS - 1), 1.0, "the last shell is the tips");
    assert!(height(0) > 0.0, "the first shell is over the skin");
}
