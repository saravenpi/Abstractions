//! New meshes are marked changed for their first frames, so one whose upload waited is drawn.
//!
//! Bevy 0.20.1 picks the pipeline of a newly shown mesh in the frame it shows, and a mesh whose upload
//! the per-frame byte cap put off to a later frame is skipped without being queued again
//! (`bevy_pbr` material.rs, `specialize_material_meshes`): it would stay undrawn until its mesh
//! changes. Marking `Mesh3d` changed for [`FRESH_FRAMES`] frames brings it back once it is uploaded.

use bevy::prelude::*;

/// Most bytes of meshes and images uploaded to the GPU in one frame: a burst of streamed chunks
/// spreads over a few frames instead of stalling one.
pub const UPLOAD_BYTES: usize = 64 << 20;

/// Frames a new mesh is marked changed: a burst of up to this many times [`UPLOAD_BYTES`] is
/// uploaded before the last mark.
pub const FRESH_FRAMES: u8 = 8;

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

/// Registers the mark of new meshes and their touch at the end of each frame.
pub(super) fn plugin(app: &mut App) {
    app.add_observer(mark)
        .add_systems(Last, touch.run_if(any_with_component::<Fresh>));
}
