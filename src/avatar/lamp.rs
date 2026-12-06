//! The shadows of the helmet lamp of the player at this machine: only that lamp casts them, so a crowd of
//! players does not cost a cube of shadow maps each. In the open it casts them when the lighting
//! setting allows it; under rock, where it is all the light there is, whenever the sun casts shadows.
//! Going under rock and coming out have a margin between them, so the lamp switches its shadows once
//! per cave, not on every step at the mouth.

use bevy::prelude::*;

use super::own::Own;
use super::spawn::Lamp;
use super::tune::{OUT_OF_ROCK, UNDER_ROCK};
use crate::render::Shelter;
use crate::settings::{Graphics, Persistent, Settings};

/// Returns true when the camera counts as under rock, with `shelter` the share of the open sky's
/// ambient light that reaches it and `was` whether it counted as under rock before: it goes under
/// below [`UNDER_ROCK`] and comes out only above [`OUT_OF_ROCK`].
pub fn under_rock(shelter: f32, was: bool) -> bool {
    match was {
        true => shelter < OUT_OF_ROCK,
        false => shelter < UNDER_ROCK,
    }
}

/// Returns true when the own lamp casts shadows, under the graphics settings `graphics`, with
/// `shelter` the share of the open sky's ambient light that reaches the camera and `was` whether
/// the lamp casts them now.
pub fn casts(graphics: &Graphics, shelter: f32, was: bool) -> bool {
    graphics.lighting.local_shadows || (graphics.shadows && under_rock(shelter, was))
}

/// Returns true when the settings changed, a lamp was just spawned, or the camera went under rock or
/// came out. A world without settings has no shadows to set.
pub fn changed(
    settings: Option<Res<Persistent<Settings>>>,
    fresh: Query<(), Added<Lamp>>,
    shelter: Option<Res<Shelter>>,
    mut under: Local<bool>,
) -> bool {
    let now = shelter.is_some_and(|shelter| under_rock(shelter.0, *under));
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
    for (lamp, mut light) in &mut lamps {
        let was = light.shadow_maps_enabled;
        let wanted = mine == Some(lamp.0) && casts(&settings.graphics, open, was);
        if light.shadow_maps_enabled != wanted {
            light.shadow_maps_enabled = wanted;
        }
    }
}
