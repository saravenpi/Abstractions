//! The voices of the impact sounds on the audio thread: a fixed bank of blip voices of its own, so
//! that a quake never silences a menu tick and a flood of chips never cuts a stomp short.
//!
//! A layer waits for its time without a voice: the travel of a far sound and the late layers of a
//! recipe hold nothing until they are about to sound. When it is due and no voice is free, it takes
//! the voice the ears hear least, if that one is quieter than itself, and lets it fall silent in a
//! few milliseconds; else the new layer is dropped. The footfalls of big animals hold a few voices
//! at most, so a herd on the horizon never takes the voices of a gunshot or a kill.

mod wait;

#[cfg(test)]
mod tests;

use bevy::math::Quat;

use super::kind::Kind;
use super::layers::layers;
use super::strike::Strike;
use super::tune::{BANK, JITTER, SWAY, WAITING};
use crate::audio::cues::voice::{Blip, Voice};
use crate::audio::dsp::rand::Rand;
use crate::audio::spatial::Spot;
use wait::{Held, Wait};

/// Seed of the jitter of the pitch between two plays of a strike.
const JITTER_SEED: u64 = 0x1A9E_C7D5;

/// Seed of the noise of the first voice; each voice takes its own multiple of it.
const NOISE_SEED: u32 = 0x85EB_CA6B;

/// Samples between two looks at the layers that wait. A layer starts on a voice two looks ahead of
/// its time, so it is never late for want of a look.
const LOOK: f32 = 32.0;

/// The bank of voices of the impact sounds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bank {
    /// The voices.
    voices: [Voice; BANK],
    /// What each voice holds: how loud the ears hear it, whether it is a footfall, whether it was
    /// taken for a louder layer.
    held: [Held; BANK],
    /// The layers waiting for their time.
    waiting: [Option<Wait>; WAITING],
    /// Samples since the last look at the layers that wait.
    since: f32,
    /// Source of the jitter of the pitch and the level.
    rand: Rand,
    /// Sample rate in hertz.
    rate: f32,
}

impl Bank {
    /// Builds a silent bank for a sample rate.
    pub fn new(rate: f32) -> Self {
        Self {
            voices: std::array::from_fn(|i| Voice::new(NOISE_SEED.wrapping_mul(i as u32 + 1))),
            held: [Held::default(); BANK],
            waiting: [None; WAITING],
            since: 0.0,
            rand: Rand::new(JITTER_SEED, 0),
            rate,
        }
    }

    /// Starts `strike` heard as `spot` says, late by its delay. Its layers wait for their time,
    /// then take a voice as [`Bank`] says; a strike under the floor of hearing takes none.
    pub fn play(&mut self, strike: Strike, spot: &Spot) {
        if !spot.heard() {
            return;
        }
        let jitter = self.rand.range(JITTER.0, JITTER.1);
        let sway = self.rand.range(SWAY.0, SWAY.1);
        let foot = strike.kind == Kind::Footfall;
        for blip in layers(&strike, jitter).slice() {
            self.enqueue(Wait {
                blip: Blip {
                    gain: blip.gain * sway,
                    delay: 0.0,
                    ..*blip
                },
                spot: *spot,
                wait: (blip.delay + spot.delay) * self.rate,
                foot,
            });
        }
        self.look();
    }

    /// Counts down the layers that wait by the samples since the last look, and starts those due.
    fn look(&mut self) {
        let since = std::mem::take(&mut self.since);
        let mut spare = (0..BANK)
            .filter(|i| self.held[*i].taken && !self.voices[*i].idle())
            .count();
        for i in 0..WAITING {
            if let Some(mut wait) = self.waiting[i] {
                wait.wait -= since;
                self.waiting[i] = self.settle(wait, &mut spare);
            }
        }
    }

    /// Turns every blow that plays with the head, whose turn is `head` now.
    pub fn turn(&mut self, head: Quat) {
        let rate = self.rate;
        for voice in self.voices.iter_mut().filter(|voice| !voice.idle()) {
            voice.ear.turn(head, rate);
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
        self.free() < BANK || self.waiting.iter().any(Option::is_some)
    }

    /// Renders one stereo frame, and what of it the cabin around ears in the seat sends back.
    pub fn frame(&mut self) -> ([f32; 2], f32) {
        self.since += 1.0;
        if self.since >= LOOK {
            self.look();
        }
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
