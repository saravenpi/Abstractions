//! Underground: how deep under the ground the camera stands, read once a frame and handed to the sky as its
//! shelter, so the ambient light fades down a cave or a hole and the cave lights read.

use bevy::prelude::*;

use super::Terrain;
use crate::render::{GameCamera, Shelter};
use crate::screens::playing;
use crate::space::Anchor;

/// Eases the shelter of the sky towards the share of its light that reaches the camera, from how far under
/// the ground the camera stands: one ground height read a frame, and no allocation.
fn shelter(
    (time, terrain, anchor): (Res<Time>, Res<Terrain>, Res<Anchor>),
    camera: Query<&GlobalTransform, With<GameCamera>>,
    mut shelter: ResMut<Shelter>,
) {
    let Ok(pose) = camera.single() else {
        return;
    };
    let at = terrain.locate(anchor.to_frame(pose.translation()));
    let depth = terrain.height(at.x, at.z) - at.y;
    let mut next = *shelter;
    next.ease(depth, time.delta_secs());
    if (next.0 - shelter.0).abs() > 1e-4 {
        *shelter = next;
    }
}

/// Opens the sky again once the planet is left, so no shelter outlives its ground.
fn open(mut shelter: ResMut<Shelter>) {
    *shelter = Shelter::default();
}

/// Registers the shelter of the camera, while playing on a planet, and its end with the planet.
pub(super) fn plugin(app: &mut App) {
    let grounded = resource_exists::<Terrain>
        .and_then(resource_exists::<Anchor>)
        .and_then(resource_exists::<Shelter>);
    app.add_systems(
        Update,
        (
            shelter.run_if(playing).run_if(grounded),
            open.run_if(resource_removed::<Terrain>.and_then(resource_exists::<Shelter>)),
        ),
    );
}
