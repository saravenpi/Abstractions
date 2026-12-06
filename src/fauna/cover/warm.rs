//! The warm-up of the coverings: every pipeline an animal near the camera can need is drawn
//! behind the boot screen, so the first animal met does not stall the frame. The coat and the
//! light through a membrane change the pipeline of a hide, and the fur texture that of a part, so
//! each covering is drawn, not one.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::material;
use super::pelt::{hide, tufts};
use crate::life::body::fine::Cover;
use crate::render::{HALFWAY, Warm, warm_skinned};

/// Returns a triangle with the vertex layout of a rigid part and of the trim of a head: positions,
/// normals, hide coordinates, tangents and colours.
pub(super) fn part_triangle() -> Mesh {
    let corners: Vec<[f32; 3]> = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0_f32, 0.0, 1.0]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0_f32, 0.0]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, vec![[1.0_f32, 0.0, 0.0, 1.0]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0_f32; 4]; 3])
    .with_inserted_indices(Indices::U32(vec![0, 1, 2]))
}

/// Has the warm-up draw the plain material of every covering on a rigid part, whole and halfway
/// through the fade an animal comes and goes with.
fn parts(
    mut warm: ResMut<Warm>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(part_triangle());
    for cover in Cover::ALL {
        let paint = materials.add(material(cover, &mut images));
        warm.add(mesh.clone(), paint.clone());
        warm.add_with(mesh.clone(), paint, HALFWAY);
    }
}

/// Has the warm-up draw the hide of every covering and the shells of fur on a skinned speck, and
/// the plain material of every covering on a rigid part, as the trims of a head.
pub(super) fn plugin(app: &mut App) {
    for cover in Cover::ALL {
        warm_skinned(app, move || hide(cover));
    }
    warm_skinned(app, tufts);
    app.add_systems(
        Startup,
        parts
            .run_if(resource_exists::<Warm>)
            .run_if(resource_exists::<Assets<Mesh>>)
            .run_if(resource_exists::<Assets<Image>>)
            .run_if(resource_exists::<Assets<StandardMaterial>>),
    );
}
