//! The level follower of a calling voice: the mean square of its shaped source, learned afresh at
//! the start of every note and held through the rests.
//!
//! A slow follower that starts from nothing, or from what a rest has let it fall to, divides by too
//! little while a note starts, and the note bursts out several times too loud. So each note opens
//! with a running mean of all it has sounded so far, exact from its first period, and only once it
//! has heard [`super::super::tune::FOLLOW`] of it does the follower slow to its time constant.

use crate::audio::dsp::filter::glide;

/// Lowest root mean square the follower divides by.
const FLOOR: f32 = 1e-3;

/// The mean square of the shaped source of a voice, followed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Follow {
    /// Per-sample coefficient of the follower once a note has sounded long enough.
    k: f32,
    /// The mean square followed.
    power: f32,
    /// Samples of the current note heard so far.
    seen: f32,
    /// Seconds into the call at which the current note began; below zero before the first.
    note: f32,
}

impl Follow {
    /// Returns a follower of time constant `seconds` at a sample `rate`, that has heard nothing.
    pub fn new(seconds: f32, rate: f32) -> Self {
        Self {
            k: glide(seconds, rate),
            power: 0.0,
            seen: 0.0,
            note: -1.0,
        }
    }

    /// Hears one sample `shaped` of the note that began `note` seconds into the call. A new note
    /// starts a new mean.
    pub fn hear(&mut self, shaped: f32, note: f32) {
        if note != self.note {
            (self.note, self.seen) = (note, 0.0);
        }
        self.seen += 1.0;
        let k = self.k.max(1.0 / self.seen);
        self.power += k * (shaped * shaped - self.power);
    }

    /// Returns the gain that brings the source to a root mean square of `rms`.
    pub fn gain(&self, rms: f32) -> f32 {
        rms / self.power.sqrt().max(FLOOR)
    }
}
