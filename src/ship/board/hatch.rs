//! The hatch: what the ship tells the rest of the game about boarding, for a prompt and for the
//! canopy.

use bevy::prelude::*;

/// Whether the player on foot stands at the hatch of the landed ship, where the board key
/// works, and whether the pilot waits for the ground beside it. The ship refreshes it every
/// frame of play; anything may read it, for a prompt.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Hatch {
    /// True while the board key would seat the player.
    pub near: bool,
    /// True while the pilot of the landed ship cannot step out: no ground collider is loaded
    /// beside the hatch yet.
    pub waiting: bool,
    /// True while the player on foot stands at the hatch of a ship whose two seats are taken,
    /// so the board key does nothing.
    pub full: bool,
}

impl Hatch {
    /// Returns the hatch of a ship the player is `near` enough to board, with nothing else to say.
    pub fn near(near: bool) -> Self {
        Self {
            near,
            ..Self::default()
        }
    }
}

/// Run condition: the player on foot stands at the hatch of the landed ship.
pub fn near_hatch(hatch: Option<Res<Hatch>>) -> bool {
    hatch.is_some_and(|hatch| hatch.near)
}
