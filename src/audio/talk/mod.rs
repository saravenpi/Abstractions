//! The voices of the players: what this player says, captured and encoded off the main thread,
//! and what the others say, played by the mixer through the air or the radio.
//!
//! The game reads the microphone through [`Capture`]: it says what to send ([`Speak`]) and takes
//! the encoded [`Packet`]s. It plays a voice by writing decoded speech into a [`Line`] of the
//! [`Bus`] with how it is heard ([`Heard`]): placed in the world through the air, or flat on the
//! radio with its band, compressor, squelch and static. The physics of who hears what is the
//! game's; this module only renders it.

mod bus;
mod capture;
mod encode;
mod flow;
mod mic;
mod play;
mod radio;
mod ring;
pub mod tune;

#[cfg(test)]
mod tests_flow;
#[cfg(test)]
mod tests_radio;
#[cfg(test)]
mod tests_ring;
#[cfg(test)]
mod tests_speech;

pub use bus::{Bus, Heard, Line, Way};
pub use capture::Capture;
pub use encode::{Packet, Speak};
pub use mic::microphones;
pub(super) use play::Voices;

use std::sync::Arc;

use bevy::prelude::*;

use super::feed::Bridge;
use super::shared::Shared;

/// The game side of the lines of the voices.
#[derive(Resource, Debug, Clone)]
pub struct Talk(Arc<Shared>);

impl Talk {
    /// Returns the lines of the voices.
    pub fn bus(&self) -> &Bus {
        &self.0.talk
    }
}

/// Registers the lines of the voices, on the bridge the mixer reads. The bridge must exist.
pub(super) fn plugin(app: &mut App) {
    let shared = app.world_mut().get_resource_or_init::<Bridge>().0.clone();
    app.insert_resource(Talk(shared));
}
