//! Sound: procedural music, ambience and effects, all synthesised in code.
//!
//! Other modules talk to this one through messages and one resource: they write [`Sound`] messages for
//! one-shot sounds of the world, placed where they start, [`AudioCue`] messages for the flat ones
//! of the interface and the cabin, and they set fields of the [`AudioScene`] resource for
//! continuous ones. Every sound of the world reaches the ears through [`spatial`]. The
//! ship and the companion need neither: `wire` reads their instruments and messages.

mod ambience;
mod call;
mod cue;
mod cues;
mod door;
mod dsp;
mod feed;
mod flight;
mod hit;
mod impact;
mod master;
mod mix;
mod music;
mod param;
mod planet;
mod scene;
mod sense;
mod shared;
mod ship;
mod shore;
mod sky;
mod source;
pub mod spatial;
mod step;
mod suit;
pub mod talk;
#[cfg(test)]
mod tests_speed;
mod throat;
mod tread;
pub mod tune;
mod vitals;
pub mod voice;
mod wire;

#[cfg(test)]
mod tests;

pub use call::Call;
pub use cue::{AudioCue, ChirpKind, StepSurface};
pub(crate) use dsp::rand::Rand;
pub use hit::{Body, Gunshot, Impact, Outer, Whoosh};
pub use impact::Footfall;
pub use scene::{AudioScene, Waking, altitude_fade};
pub use ship::feed::{Ch, HULLS, HullSound};
pub use ship::tune::EARSHOT;
pub use spatial::{Listener, Origin, Sound};
pub use step::{Contact, Step};
pub use talk::{Talk, microphones};

use bevy::audio::AddAudioSource;
use bevy::prelude::*;

/// The systems that fill [`AudioScene`] from the world, in `Update`.
///
/// A system that overrides a field the audio module fills itself must run after this set.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Sensing;

/// Registers the cue message, the scene and the audio systems.
pub(super) fn plugin(app: &mut App) {
    app.add_message::<AudioCue>()
        .init_resource::<AudioScene>()
        .add_audio_source::<source::Synth>()
        .add_plugins((
            door::plugin,
            feed::plugin,
            hit::plugin,
            impact::plugin,
            sense::plugin,
            sky::plugin,
            spatial::plugin,
            wire::plugin,
            vitals::plugin,
        ));
    talk::plugin(app);
}
