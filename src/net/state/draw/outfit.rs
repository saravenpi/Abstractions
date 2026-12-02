//! What the robots of the other players wear: each puppet carries the outfit its vitals say,
//! which the body shows as armor on its segments and a backpack on its back.

use bevy::prelude::*;

use crate::avatar::Outfit;
use crate::net::state::Remote;
use crate::net::state::track::Remotes;

/// Gives the puppet of each robot the outfit of its newest vitals, when it changed.
pub fn outfits(remotes: Res<Remotes>, mut puppets: Query<&mut Outfit, With<Remote>>) {
    for (player, track) in &remotes.robots {
        let (Some(puppet), Some(vitals)) = (track.puppet, remotes.vitals.get(player)) else {
            continue;
        };
        if let Ok(mut outfit) = puppets.get_mut(puppet) {
            outfit.set_if_neq(Outfit::from_bytes(vitals.wear));
        }
    }
}
