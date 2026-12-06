//! The exposure of the mirror camera: the one the game camera is metered to, so an actor in the
//! water is as bright as the same actor on land and the water shader shows it as the game camera
//! would.

use bevy::camera::Exposure;
use bevy::prelude::*;

use super::MirrorCamera;
use crate::render::{Metered, PlaceLit};

/// Gives the mirror camera the exposure the game camera is metered to.
pub(super) fn expose(metered: Res<Metered>, mut mirrors: Query<&mut Exposure, With<MirrorCamera>>) {
    for mut exposure in &mut mirrors {
        if exposure.ev100 != metered.ev {
            exposure.ev100 = metered.ev;
        }
    }
}

/// Registers the exposure, which runs when the metered exposure changes or a mirror camera is new.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        PostUpdate,
        expose
            .run_if(resource_exists::<Metered>)
            .run_if(resource_changed::<Metered>.or_else(any_match_filter::<Added<MirrorCamera>>))
            .after(PlaceLit),
    );
}
