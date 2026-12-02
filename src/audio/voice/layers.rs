//! The layers a call adds over its source, sample by sample: the sub a big body rumbles under its
//! note, the buzz that makes a scream rough, and the screech that bends a whistle in pain.
//!
//! The buzz is a fast swell and fall of the level, 40 to 120 times a second: amplitude modulation in
//! the band of roughness that sets screams apart from every other call (Arnal et al. 2015). The
//! screech is phase modulation off the harmonics, so its sidebands grate.

use std::f32::consts::TAU;

use super::tune::{SCREECH, SCREECH_TOP, SUB_FLOOR};
use crate::audio::dsp::osc::{Phasor, sine};

/// The phases of the layers of one voice.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Layers {
    /// Phase of the sub.
    sub: Phasor,
    /// Phase of the buzz.
    buzz: Phasor,
    /// Phase of the modulator of the screech.
    bend: Phasor,
}

/// Returns the pitch in hertz of the sub under a note at `hz`: an octave down while that stays over
/// [`SUB_FLOOR`], else the note itself.
pub fn deep(hz: f32) -> f32 {
    match 0.5 * hz >= SUB_FLOOR {
        true => 0.5 * hz,
        false => hz,
    }
}

impl Layers {
    /// Returns one sample of the sub under a note at `hz`, at the sample `rate`.
    pub fn sub(&mut self, hz: f32, rate: f32) -> f32 {
        sine(self.sub.tick(deep(hz) / rate))
    }

    /// Returns the gain of the buzz now, between `1 - depth` and 1, for a buzz of `depth` at `hz`.
    pub fn buzz(&mut self, (depth, hz): (f32, f32), rate: f32) -> f32 {
        let swing = 0.5 + 0.5 * sine(self.buzz.tick(hz / rate));
        1.0 - depth.clamp(0.0, 1.0) * swing
    }

    /// Returns the turns by which the screech bends the phase of a whistle at `hz`, for an `index` in
    /// radians, held low enough that no sideband passes [`SCREECH_TOP`] of the `rate`.
    pub fn bend(&mut self, hz: f32, index: f32, rate: f32) -> f32 {
        let step = SCREECH.1 * hz;
        let room = ((SCREECH_TOP * rate - hz) / step.max(1.0) - 1.0).max(0.0);
        index.min(room) * sine(self.bend.tick(step / rate)) / TAU
    }
}
