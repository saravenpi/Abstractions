//! Optional `.glb` PBR override loader for the companion drone (`assets/models/companion.glb`).
//!
//! When `models/companion.glb` exists on disk, its full multi-material scene attaches under each
//! companion [`Head`] and replaces the procedural body shell while preserving the live animated
//! `Display::face` screen, antenna tip and thruster glow.

use bevy::asset::RenderAssetUsages;
use bevy::gltf::GltfAssetLabel;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use bevy::world_serialization::WorldAssetRoot;

use super::motion::Head;
use super::shapes::Shapes;
use crate::skin::{asset_exists, gltf_ready, rewrite_meshes};

/// Asset-relative path to the optional companion override model.
const PATH: &str = "models/companion.glb";

/// Marks that `models/companion.glb` exists on disk and its procedural body shell is blanked.
#[derive(Resource, Debug, Default)]
struct CompanionScene {
    /// Whether the procedural body shell in [`Shapes`] has already been blanked.
    blanked: bool,
}

/// Marker placed on a companion [`Head`] once the `.glb` chassis scene has been attached.
#[derive(Component, Debug)]
struct Attached;

/// Registers the companion `.glb` override systems when glTF asset stores exist.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, detect_model.run_if(gltf_ready))
        .add_systems(
            Update,
            (
                blank_shell.run_if(
                    resource_exists::<CompanionScene>
                        .and_then(resource_exists::<Shapes>)
                        .and_then(resource_exists::<Assets<Mesh>>),
                ),
                attach_scene
                    .run_if(resource_exists::<CompanionScene>.and_then(any_with_component::<Head>)),
            ),
        );
}

/// Enables the companion `.glb` override if `assets/models/companion.glb` exists on disk.
fn detect_model(mut commands: Commands) {
    if asset_exists(PATH) {
        commands.insert_resource(CompanionScene::default());
    }
}

/// Blanks the procedural body shell meshes once so only the `.glb` chassis renders.
fn blank_shell(
    mut state: ResMut<CompanionScene>,
    mut shapes: ResMut<Shapes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mesh_3d: Query<&mut Mesh3d>,
) {
    if state.blanked {
        return;
    }
    state.blanked = true;
    let blank = meshes.add(Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    ));
    let swaps = [
        (shapes.body[0].clone(), blank.clone()),
        (shapes.body[1].clone(), blank.clone()),
    ];
    shapes.body = [blank.clone(), blank];
    rewrite_meshes(&swaps, &mut mesh_3d);
}

/// Attaches the full multi-material `models/companion.glb` scene under every new companion head.
fn attach_scene(
    mut commands: Commands,
    server: Res<AssetServer>,
    heads: Query<Entity, (With<Head>, Without<Attached>)>,
) {
    for head in &heads {
        let scene = server.load(GltfAssetLabel::Scene(0).from_asset(PATH));
        commands.entity(head).insert(Attached).with_child((
            WorldAssetRoot(scene),
            Transform::default(),
            Visibility::default(),
        ));
    }
}
