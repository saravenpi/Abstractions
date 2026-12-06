//! Meshes are marked changed when Bevy would otherwise keep drawing them from stale data.
//!
//! Bevy 0.20.1 picks the pipeline of a newly shown mesh in the frame it shows, and a mesh whose upload
//! the per-frame byte cap put off to a later frame is skipped without being queued again
//! (`bevy_pbr` material.rs, `specialize_material_meshes`): it would stay undrawn until its mesh
//! changes. Marking `Mesh3d` changed for [`FRESH_FRAMES`] frames brings it back once it is uploaded.
//!
//! A mesh asset edited in place is freed and given a new place in the vertex and index buffers
//! (`bevy_render` mesh/allocator.rs), but an entity reads that place only when it is extracted again,
//! on a change of its own (`bevy_pbr` render/mesh.rs, `extract_meshes_for_gpu_building`). A still
//! entity would keep drawing from the old place, through another mesh's vertices: stray triangles.
//! Marking each `Mesh3d` that holds an edited asset changed makes Bevy read the new place.

use bevy::platform::collections::HashSet;
use bevy::prelude::*;

use super::tune::FRESH_FRAMES;

/// Frames left in which a new mesh is marked changed.
#[derive(Component)]
pub struct Fresh(pub u8);

/// Marks every mesh as it is given a `Mesh3d`, a first one or a new one in place of the last, as a
/// chunk does when it changes its level of detail.
fn mark(insert: On<Insert<Mesh3d>>, mut commands: Commands) {
    commands
        .entity(insert.entity)
        .try_insert(Fresh(FRESH_FRAMES));
}

/// Marks the `Mesh3d` of each fresh mesh changed and counts its frame, and forgets it after the last.
fn touch(mut commands: Commands, mut fresh: Query<(Entity, &mut Mesh3d, &mut Fresh)>) {
    for (entity, mut mesh, mut left) in &mut fresh {
        mesh.set_changed();
        left.0 = left.0.saturating_sub(1);
        if left.0 == 0 {
            commands.entity(entity).remove::<Fresh>();
        }
    }
}

/// Marks changed the `Mesh3d` of every entity whose mesh asset was edited in place this frame.
fn edited(
    mut events: MessageReader<AssetEvent<Mesh>>,
    mut ids: Local<HashSet<AssetId<Mesh>>>,
    mut meshes: Query<&mut Mesh3d>,
) {
    ids.clear();
    ids.extend(events.read().filter_map(|event| match event {
        AssetEvent::Modified { id } => Some(*id),
        _ => None,
    }));
    if ids.is_empty() {
        return;
    }
    for mut mesh in &mut meshes {
        if ids.contains(&mesh.0.id()) {
            mesh.set_changed();
        }
    }
}

/// Registers the mark of new meshes, their touch and the mark of edited meshes at the end of each
/// frame, after the asset events of the frame are written.
pub(super) fn plugin(app: &mut App) {
    app.add_message::<AssetEvent<Mesh>>()
        .add_observer(mark)
        .add_systems(
            Last,
            (
                touch.run_if(any_with_component::<Fresh>),
                edited.run_if(on_message::<AssetEvent<Mesh>>),
            ),
        );
}
