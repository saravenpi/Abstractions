//! Loading the ground materials off the main thread and binding them to the material of the world.
//!
//! Decoding sixteen PNG files and making their mipmaps takes a few hundred milliseconds, so it runs on the
//! pool of background tasks once the material exists. Until it ends the ground keeps its plain colours,
//! which are the far look of the same materials. When it ends the arrays and the frame texture are bound to
//! the material once, and from then on only the frame texture changes, in place.

use bevy::asset::AssetEventSystems;
use bevy::prelude::*;
use bevy::shader::Shader;
use bevy::tasks::{
    AsyncComputeTaskPool, Task, TaskPool, block_on, futures_lite::future::poll_once,
};

use super::frame::{follow, frame_map};
use super::layers::{self, Arrays, KindsUniform};
use super::{GroundMaterial, PropAssets};
use crate::space::Anchor;
use crate::world::lands::KINDS;

/// The arrays being built in the background.
#[derive(Resource)]
struct Building(Task<Option<Arrays>>);

/// The textures of the ground materials once they are built: the two arrays and the frame.
#[derive(Resource, Clone, Debug)]
pub struct GroundLayers {
    /// The albedo array.
    pub albedo: Handle<Image>,
    /// The normal, roughness and height array.
    pub pack: Handle<Image>,
    /// The texture of the planet frame, written by [`follow`].
    pub frame: Handle<Image>,
}

/// Starts building the arrays in the background.
fn start(mut commands: Commands) {
    let pool = AsyncComputeTaskPool::get_or_init(TaskPool::default);
    commands.insert_resource(Building(pool.spawn(async { layers::build() })));
}

/// Takes the arrays once they are built and stores them with a fresh frame texture. A failed build is
/// logged and leaves the ground with its plain colours.
fn finish(
    mut commands: Commands,
    mut building: ResMut<Building>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(built) = block_on(poll_once(&mut building.0)) else {
        return;
    };
    commands.remove_resource::<Building>();
    let Some(arrays) = built else {
        warn!("the ground materials could not be read: the ground keeps its plain colours");
        return;
    };
    commands.insert_resource(GroundLayers {
        albedo: images.add(arrays.albedo),
        pack: images.add(arrays.pack),
        frame: images.add(frame_map()),
    });
}

/// Binds the textures of the ground materials to the material of the world, when either is new.
fn bind(
    layers: Res<GroundLayers>,
    assets: Res<PropAssets>,
    mut materials: ResMut<Assets<GroundMaterial>>,
) {
    let kinds = KindsUniform::of(&KINDS, true);
    let bound = |material: &GroundMaterial| {
        let extension = &material.extension;
        extension.frame.as_ref() == Some(&layers.frame) && extension.kinds == kinds
    };
    if materials.get(&assets.material).is_none_or(bound) {
        return;
    }
    let Some(mut material) = materials.get_mut(&assets.material) else {
        return;
    };
    material.extension.albedo = Some(layers.albedo.clone());
    material.extension.pack = Some(layers.pack.clone());
    material.extension.frame = Some(layers.frame.clone());
    material.extension.kinds = kinds;
}

/// Builds the ground materials once the material of the world exists, binds them, and keeps their frame
/// on the anchor before the frame's asset changes are sent to the renderer. An app that draws nothing, as
/// in the tests, builds nothing.
pub(super) fn plugin(app: &mut App) {
    if !app.world().contains_resource::<Assets<Shader>>() {
        return;
    }
    let unbuilt = not(resource_exists::<Building>.or_else(resource_exists::<GroundLayers>));
    let rebind = resource_added::<GroundLayers>.or_else(resource_changed::<PropAssets>);
    let moved = resource_added::<GroundLayers>.or_else(resource_changed::<Anchor>);
    app.add_systems(
        Update,
        (
            start.run_if(resource_exists::<PropAssets>.and_then(unbuilt)),
            finish.run_if(resource_exists::<Building>),
        ),
    )
    .add_systems(
        PostUpdate,
        (
            bind.run_if(
                resource_exists::<GroundLayers>
                    .and_then(resource_exists::<PropAssets>)
                    .and_then(rebind),
            ),
            follow.run_if(
                resource_exists::<GroundLayers>
                    .and_then(resource_exists::<Anchor>)
                    .and_then(moved),
            ),
        )
            .chain()
            .before(AssetEventSystems),
    );
}
