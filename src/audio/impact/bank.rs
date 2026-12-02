//! The voices of the impact sounds on the audio thread: a fixed bank of blip voices of its own, so
//! that a quake never silences a menu tick and a flood of chips never cuts a stomp short.

use super::layers::layers;
use super::strike::Strike;
use super::tune::{BANK, JITTER};
use crate::audio::cues::voice::{Blip, Voice};
use crate::audio::dsp::rand::Rand;
use crate::audio::spatial::Spot;

/// Seed of the jitter of the pitch between two plays of a strike.
const JITTER_SEED: u64 = 0x1A9E_C7D5;

/// Seed of the noise of the first voice; each voice takes its own multiple of it.
const NOISE_SEED: u32 = 0x85EB_CA6B;

/// The bank of voices of the impact sounds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bank {
    /// The voices.
    voices: [Voice; BANK],
    /// Source of the jitter of the pitch.
    rand: Rand,
    /// Sample rate in hertz.
    rate: f32,
}

impl Bank {
    /// Builds a silent bank for a sample rate.
    pub fn new(rate: f32) -> Self {
        Self {
            voices: std::array::from_fn(|i| Voice::new(NOISE_SEED.wrapping_mul(i as u32 + 1))),
            rand: Rand::new(JITTER_SEED, 0),
            rate,
        }
    }

    /// Starts `strike` heard as `spot` says, late by its delay. Its layers take free voices, the
    /// most important first; the layers that find none are dropped, and a strike under the floor of
    /// hearing takes none.
    pub fn play(&mut self, strike: Strike, spot: &Spot) {
        if !spot.heard() {
            return;
        }
        let jitter = self.rand.range(JITTER.0, JITTER.1);
        let sound = layers(&strike, jitter);
        let rate = self.rate;
        let free = self.voices.iter_mut().filter(|voice| voice.idle());
        for (voice, blip) in free.zip(sound.slice()) {
            let late = Blip {
                delay: blip.delay + spot.delay,
                ..*blip
            };
            voice.start(late, 1.0, 1.0, rate);
            voice.ear.place(spot, rate);
            voice.ui = false;
        }
    }

    /// Returns how many voices are free.
    #[cfg(test)]
    pub fn free(&self) -> usize {
        self.voices.iter().filter(|voice| voice.idle()).count()
    }

    /// Returns true while any layer is sounding or waiting to.
    #[cfg(test)]
    pub fn busy(&self) -> bool {
        self.free() < BANK
    }

    /// Renders one stereo frame, and what of it the cabin around ears in the seat sends back.
    pub fn frame(&mut self) -> ([f32; 2], f32) {
        let (mut sum, mut sent) = ([0.0; 2], 0.0);
        for voice in self.voices.iter_mut().filter(|voice| !voice.idle()) {
            let sample = voice.frame();
            let [left, right] = voice.ear.frame(sample, sample);
            sum = [sum[0] + left, sum[1] + right];
            sent += 0.5 * (left + right) * voice.ear.room();
        }
        (sum, sent)
    }
}
