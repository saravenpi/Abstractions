//! Skinned warm-up specks: a mesh bent by joints selects its own pipeline, and an animal is the
//! first one most players meet, so the warm-up draws a tiny skinned triangle in each material
//! registered with [`warm_skinned`]. The triangle carries the vertex layout of an animal hide:
//! positions, normals, colours, two coordinate sets, joints and their weights.
//!
//! Bevy 0.20 picks the skinned pipeline from the joints in the vertex layout, and the bind group
//! from a skin in `SkinUniforms` (bevy_pbr `render/mesh.rs`, `is_skinned` and `SetMeshBindGroup`).
//! `extract_skins` (`render/skin.rs`) allocates that skin on the frame the entity's `ViewVisibility`
//! turns on, the frame its mesh is first queued, and frees it while the entity is hidden: a hidden
//! speck uploads nothing, so hiding it first would not help. What keeps the two together is that
//! each speck carries its `SkinnedMesh`, its own joint, from the command that spawns it, and that no
//! copy draws a jointed mesh without one (see `copy`).

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::{NoAutoAabb, NoFrustumCulling};
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

use super::{HALFWAY, SPECK, Spawner, Warm};

/// Returns a triangle with the vertex layout of an animal hide, every corner bound to joint 0.
pub(super) fn triangle() -> Mesh {
    let corners: Vec<[f32; 3]> = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0_f32, 0.0, 1.0]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0_f32; 4]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0_f32, 0.0]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, vec![[0.0_f32, 0.0]; 3])
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_JOINT_INDEX,
        VertexAttributeValues::Uint16x4(vec![[0_u16; 4]; 3]),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_JOINT_WEIGHT,
        vec![[1.0_f32, 0.0, 0.0, 0.0]; 3],
    )
    .with_inserted_indices(Indices::U32(vec![0, 1, 2]))
}

/// Makes every warm-up draw the skinned triangle in a material made by `make`. Call it once per
/// material an animal hide is drawn with, from the plugin that owns the material.
pub fn warm_skinned<M: Material>(app: &mut App, make: impl Fn() -> M + Send + Sync + 'static) {
    let register = move |mut warm: ResMut<Warm>,
                         mut meshes: ResMut<Assets<Mesh>>,
                         mut materials: ResMut<Assets<M>>| {
        let (mesh, material) = (meshes.add(triangle()), materials.add(make()));
        warm.skinned.push(Box::new(move |entity| {
            entity.insert((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone())));
        }));
    };
    app.add_systems(
        Startup,
        register
            .run_if(resource_exists::<Warm>)
            .run_if(resource_exists::<Assets<Mesh>>)
            .run_if(resource_exists::<Assets<M>>),
    );
}

/// Spawns each skinned speck of `spawners` under `root` twice, whole and halfway through its fade,
/// each its own joint, and returns how many it spawned. Without the inverse bind poses store, as
/// in a world with no renderer, it spawns none.
pub(super) fn spawn(
    commands: &mut Commands,
    root: Entity,
    spawners: &[Spawner],
    binds: Option<&mut Assets<SkinnedMeshInverseBindposes>>,
) -> usize {
    let Some(binds) = binds else {
        return 0;
    };
    let poses = binds.add(SkinnedMeshInverseBindposes::from(vec![Mat4::IDENTITY]));
    for spawner in spawners {
        for fade in [None, Some(HALFWAY)] {
            let speck = Transform::from_scale(Vec3::splat(SPECK));
            let mut entity = commands.spawn((speck, NoFrustumCulling, NoAutoAabb, ChildOf(root)));
            let joints = vec![entity.id()];
            let inverse_bindposes = poses.clone();
            entity.insert(SkinnedMesh {
                inverse_bindposes,
                joints,
            });
            if let Some(range) = fade {
                entity.insert(range);
            }
            spawner(&mut entity);
        }
    }
    info!(
        "warm-up spawned {} skinned specks with their joints",
        2 * spawners.len()
    );
    2 * spawners.len()
}

#[cfg(test)]
impl Warm {
    /// Spawns every extra and every skinned spawner on an entity of its own in `world`, without
    /// joints, so a test can read what the warm-up draws.
    pub(crate) fn spawn_each(&self, world: &mut World) {
        {
            let mut commands = world.commands();
            for spawner in self.extra.iter().chain(&self.skinned) {
                spawner(&mut commands.spawn_empty());
            }
        }
        world.flush();
    }
}
