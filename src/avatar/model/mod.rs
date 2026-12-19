//! Optional GPU-skinned `.glb` override loader for the player avatar (`assets/models/avatar.glb`).
//!
//! When `models/avatar.glb` exists on disk, the procedural segment meshes are blanked and the full
//! multi-material skinned spacesuit scene attaches under each [`Avatar`], driven every frame by
//! the live transforms of the procedural [`Bone`] skeleton in [`pose`].

mod pose;

use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;
use bevy::world_serialization::WorldAssetRoot;

use super::{Avatar, AvatarSet, Looks};
use crate::skin::{asset_exists, empty_mesh, gltf_ready, rewrite_meshes};

/// Asset-relative path to the optional GPU-skinned avatar model.
const PATH: &str = "models/avatar.glb";

/// Marks that `models/avatar.glb` exists on disk and tracks whether procedural meshes are blanked.
#[derive(Resource, Debug, Default)]
struct AvatarScene {
    /// Whether the procedural avatar meshes in [`Looks`] have already been blanked.
    blanked: bool,
}

/// Marker placed on an [`Avatar`] once its skinned `.glb` scene child has been spawned.
#[derive(Component, Debug)]
struct Attached;

/// Links a spawned skinned `.glb` scene root back to its parent [`Avatar`] entity.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct SkinnedRoot(pub Entity);

/// Registers the GPU-skinned avatar override systems when glTF asset stores exist.
pub(in crate::avatar) fn plugin(app: &mut App) {
    app.add_systems(Startup, detect_model.run_if(gltf_ready))
        .add_systems(
            Update,
            (
                blank_procedural.run_if(
                    resource_exists::<AvatarScene>
                        .and_then(resource_exists::<Looks>)
                        .and_then(resource_exists::<Assets<Mesh>>),
                ),
                attach_scene
                    .run_if(resource_exists::<AvatarScene>.and_then(any_with_component::<Avatar>)),
                pose::bind_rigs.run_if(any_with_component::<SkinnedRoot>),
                pose::drive_rigs
                    .after(AvatarSet::Animate)
                    .run_if(any_with_component::<pose::SkinnedRig>),
            ),
        );
}

/// Enables the GPU-skinned avatar override if `assets/models/avatar.glb` exists on disk.
fn detect_model(mut commands: Commands) {
    if asset_exists(PATH) {
        commands.insert_resource(AvatarScene::default());
    }
}

/// Blanks all procedural rigid avatar segment, visor and lamp-lens meshes once.
fn blank_procedural(
    mut state: ResMut<AvatarScene>,
    mut looks: ResMut<Looks>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mesh_3d: Query<&mut Mesh3d>,
) {
    if state.blanked {
        return;
    }
    state.blanked = true;
    let blank = meshes.add(empty_mesh());
    let mut swaps = Vec::new();
    let mut clear = |slot: &mut Handle<Mesh>| {
        swaps.push((slot.clone(), blank.clone()));
        *slot = blank.clone();
    };
    for mesh in &mut looks.segments {
        clear(mesh);
    }
    for mesh in &mut looks.far {
        clear(mesh);
    }
    clear(&mut looks.visor);
    clear(&mut looks.lens);
    rewrite_meshes(&swaps, &mut mesh_3d);
}

/// Attaches the GPU-skinned `models/avatar.glb` scene under every new [`Avatar`].
fn attach_scene(
    mut commands: Commands,
    server: Res<AssetServer>,
    avatars: Query<Entity, (With<Avatar>, Without<Attached>)>,
) {
    for avatar in &avatars {
        let scene = server.load(GltfAssetLabel::Scene(0).from_asset(PATH));
        commands.entity(avatar).insert(Attached).with_child((
            SkinnedRoot(avatar),
            WorldAssetRoot(scene),
            Transform::default(),
            Visibility::default(),
        ));
    }
}
