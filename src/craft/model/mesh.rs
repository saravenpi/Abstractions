//! Models as meshes in the world: one mesh for each finish of a model, each with the material of
//! its finish, so wood stays dull, metal shines and crystal gleams.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::{Finish, Tri};

/// The materials of the three finishes, in the order of [`Finish::ALL`]. Each is white: a model
/// carries its colours on its corners.
pub type Paints = [Handle<StandardMaterial>; 3];

/// Returns the materials of the three finishes, made in `materials`.
pub fn paints(materials: &mut Assets<StandardMaterial>) -> Paints {
    let made = |(metallic, perceptual_roughness, reflectance): (f32, f32, f32)| StandardMaterial {
        base_color: Color::WHITE,
        metallic,
        perceptual_roughness,
        reflectance,
        ..default()
    };
    [(0.0, 0.85, 0.35), (0.7, 0.36, 0.5), (0.0, 0.16, 0.7)].map(|look| materials.add(made(look)))
}

/// Returns the mesh of the triangles of `tris` that `keep` says to keep, or nothing when none are.
fn built(tris: &[Tri], keep: impl Fn(&Tri) -> bool) -> Option<Mesh> {
    let kept: Vec<&Tri> = tris.iter().filter(|tri| keep(tri)).collect();
    if kept.is_empty() {
        return None;
    }
    let corners = kept.iter().flat_map(|tri| (0..3).map(move |i| (tri, i)));
    let pos: Vec<[f32; 3]> = corners
        .clone()
        .map(|(tri, i)| tri.v[i].to_array())
        .collect();
    let normal: Vec<[f32; 3]> = corners
        .clone()
        .map(|(tri, i)| tri.n[i].to_array())
        .collect();
    let rgba = |tri: &Tri| [tri.color[0], tri.color[1], tri.color[2], 1.0];
    let color: Vec<[f32; 4]> = corners.map(|(tri, _)| rgba(tri)).collect();
    let count = pos.len() as u32;
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, color)
    .with_inserted_indices(Indices::U32((0..count).collect()));
    Some(mesh)
}

/// Returns one mesh of every triangle of `tris`, whatever its finish.
pub fn mesh(tris: &[Tri]) -> Mesh {
    built(tris, |_| true).unwrap_or_else(|| {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
    })
}

/// Returns the mesh of each finish of `tris`, in the order of [`Finish::ALL`], or nothing for a
/// finish the model does not have.
pub fn meshes(tris: &[Tri]) -> [Option<Mesh>; 3] {
    Finish::ALL.map(|finish| built(tris, |tri| tri.finish == finish))
}

/// Draws the model `tris` under `root`, with `paints`: a child for each finish it has. The meshes
/// are made once the commands run; a root gone by then, or a world without meshes, draws nothing.
pub fn dress(commands: &mut Commands, root: Entity, tris: Vec<Tri>, paints: Paints) {
    commands.queue(move |world: &mut World| {
        if world.get_entity(root).is_err() {
            return;
        }
        let Some(mut store) = world.get_resource_mut::<Assets<Mesh>>() else {
            return;
        };
        let made = meshes(&tris).map(|mesh| mesh.map(|mesh| store.add(mesh)));
        for (mesh, paint) in made.into_iter().zip(paints) {
            if let Some(mesh) = mesh {
                world.spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(paint),
                    Transform::default(),
                    ChildOf(root),
                ));
            }
        }
    });
}
