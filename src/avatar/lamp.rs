//! The shadows of the lamp of the robot the player plays: only that lamp casts them, so a crowd of
//! players does not cost a cube of shadow maps each. In the open it casts them when the lighting
//! setting allows it; under rock, where it is all the light there is, whenever the sun casts shadows.

use bevy::prelude::*;

use super::own::Own;
use super::spawn::Lamp;
use super::tune::UNDER_ROCK;
use crate::render::Shelter;
use crate::settings::{Graphics, Persistent, Settings};

/// Returns true when the own lamp casts shadows, under the graphics settings `graphics`, with
/// `shelter` the share of the open sky's ambient light that reaches the camera.
pub fn casts(graphics: &Graphics, shelter: f32) -> bool {
    graphics.lighting.local_shadows || (graphics.shadows && shelter < UNDER_ROCK)
}

/// Returns true when the settings changed, a lamp was just spawned, or the camera went under rock or
/// came out. A world without settings has no shadows to set.
pub fn changed(
    settings: Option<Res<Persistent<Settings>>>,
    fresh: Query<(), Added<Lamp>>,
    shelter: Option<Res<Shelter>>,
    mut under: Local<bool>,
) -> bool {
    let now = shelter.is_some_and(|shelter| shelter.0 < UNDER_ROCK);
    let flipped = now != *under;
    *under = now;
    settings.is_some_and(|settings| settings.is_changed() || !fresh.is_empty() || flipped)
}

/// Lets the own lamp cast shadows when [`casts`] says so, and no other lamp.
pub fn shadows(
    settings: Res<Persistent<Settings>>,
    shelter: Option<Res<Shelter>>,
    own: Own,
    mut lamps: Query<(&Lamp, &mut PointLight)>,
) {
    let mine = own.body().map(|(_, body)| body);
    let open = shelter.map_or(1.0, |shelter| shelter.0);
    let allowed = casts(&settings.graphics, open);
    for (lamp, mut light) in &mut lamps {
        let wanted = allowed && mine == Some(lamp.0);
        if light.shadow_maps_enabled != wanted {
            light.shadow_maps_enabled = wanted;
        }
    }
}
