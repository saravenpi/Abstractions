//! The fall as plain data: how long ago it was, why, where, and what the sequence shows at each
//! moment. Nothing here touches a node, so the tests run it alone.

use bevy::prelude::*;

use super::cause::Cause;
use super::tune::{EASE, PANEL_AT, READY_AT, SLOW, VEIL_HOLD, VEIL_IN};

/// The robot of this machine fell and waits for the player to respawn it.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct Fallen {
    /// Real seconds since the fall.
    pub since: f32,
    /// Why it fell.
    pub cause: Cause,
    /// Metres from the centre of the base, or nothing off the planet of the base.
    pub from_base: Option<f64>,
    /// Whether it carried gear, which waits where it fell.
    pub carried: bool,
}

/// The black veil that clears after the respawn.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub struct Rising {
    /// Real seconds since the respawn.
    pub since: f32,
}

impl Fallen {
    /// Returns a fall that just happened.
    pub fn new(cause: Cause, from_base: Option<f64>, carried: bool) -> Self {
        Self {
            since: 0.0,
            cause,
            from_base,
            carried,
        }
    }

    /// Returns whether the panel that says what happened shows.
    pub fn panel(&self) -> bool {
        self.since >= PANEL_AT
    }

    /// Returns whether the respawn button takes a press.
    pub fn ready(&self) -> bool {
        self.since >= READY_AT
    }

    /// Returns how far the dark veil has covered the world, from 0 to 1: none while the robot goes
    /// down, then all of it by [`VEIL_IN`].
    pub fn veil(&self) -> f32 {
        ((self.since - VEIL_HOLD) / (VEIL_IN - VEIL_HOLD)).clamp(0.0, 1.0)
    }

    /// Returns the pace of the world: it eases to [`SLOW`] alone in the world, and never slows in
    /// a session, where the others play on.
    pub fn pace(&self, alone: bool) -> f32 {
        let t = (self.since / EASE).clamp(0.0, 1.0);
        let eased = t * t * (3.0 - 2.0 * t);
        [1.0, 1.0 - (1.0 - SLOW) * eased][usize::from(alone)]
    }
}
