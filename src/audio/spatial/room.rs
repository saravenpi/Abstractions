//! A small room as its reflections: a few early reflections off its walls, alternating between the
//! ears, then a dense tail of two damped loops that dies in its decay time, and the boxy rise of its
//! lowest modes. Its [`Shape`] says which room: the cabin of the ship, about 1.5 cubic metres,
//! reflects within 2 to 6 milliseconds and dies in about 0.15 seconds; the hall of the habitat
//! reflects within 6 to 25 milliseconds and dies in about half a second.
//!
//! It is cheap: six taps of one delay line, two damped feedback combs and one band-pass, about 30
//! floating point operations per sample. No convolution.

use super::shape::{Shape, TAPS};
use super::tune::{CABIN, ROOM_LINE, SEAT};
use crate::audio::dsp::filter::{Lag, Svf, pole};

/// Mask that wraps an index into the lines.
const MASK: usize = ROOM_LINE - 1;

/// A room: what goes in comes back as its reflections only, in two channels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Room {
    /// What came in, for the early reflections.
    early: [f32; ROOM_LINE],
    /// What each loop of the tail sends round again.
    tail: [[f32; ROOM_LINE]; 2],
    /// Where the next sample is written in every line.
    at: usize,
    /// The early reflections as delays in samples, their gains and their ears.
    taps: [(usize, f32, usize); TAPS],
    /// Delay of each loop of the tail in samples, and the gain each pass keeps.
    loops: [(usize, f32); 2],
    /// The damping of each loop, and its coefficient: the walls take the highs on each pass.
    damp: ([Lag; 2], f32),
    /// The modes of the room.
    modes: Svf,
    /// How much they add, and the share of the reflections the ears hear.
    mix: (f32, f32),
}

impl Room {
    /// Builds a silent room of `shape` for a sample `rate`. The gain of a loop follows from the
    /// decay: a pass of `d` seconds keeps `10^(-3 d / T60)`, so the tail is 60 dB down after `T60`.
    pub fn new(rate: f32, shape: &Shape) -> Self {
        let samples = |ms: f32| ((ms * 1.0e-3 * rate) as usize).clamp(1, ROOM_LINE - 2);
        let taps = shape.taps.map(|(ms, gain, ear)| (samples(ms), gain, ear));
        let keep = |ms: f32| 10.0_f32.powf(-3.0 * ms * 1.0e-3 / shape.decay);
        let mut modes = Svf::default();
        modes.tune(shape.modes.0, shape.modes.1, rate);
        Self {
            early: [0.0; ROOM_LINE],
            tail: [[0.0; ROOM_LINE]; 2],
            at: 0,
            taps,
            loops: shape.loops.map(|ms| (samples(ms), keep(ms))),
            damp: ([Lag::default(); 2], pole(shape.damp, rate)),
            modes,
            mix: (shape.modes.2, shape.wet),
        }
    }

    /// Returns the sample written `late` samples before the next one in `line`.
    fn read(line: &[f32; ROOM_LINE], at: usize, late: usize) -> f32 {
        line[(at + ROOM_LINE - late) & MASK]
    }

    /// Renders the reflections of one sample `x` of what sounds in the room.
    pub fn frame(&mut self, x: f32) -> [f32; 2] {
        let boxy = x + self.mix.0 * self.modes.band(x);
        self.early[self.at] = boxy;
        let mut out = [0.0; 2];
        let mut first = 0.0;
        for (late, gain, ear) in self.taps {
            let echo = Self::read(&self.early, self.at, late) * gain;
            out[ear] += echo;
            first += echo;
        }
        let mut tail = 0.0;
        for (i, (late, keep)) in self.loops.into_iter().enumerate() {
            let back = Self::read(&self.tail[i], self.at, late);
            let damped = self.damp.0[i].to(back, self.damp.1);
            let sent = first + keep * damped;
            self.tail[i][self.at] = sent;
            tail += 0.5 * sent;
        }
        self.at = (self.at + 1) & MASK;
        out.map(|side| (side + 0.5 * tail) * self.mix.1)
    }
}

/// The seat: what the ships make, quieter for ears in the cabin than for a chase view, and the
/// cabin around those ears.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seat {
    /// The cabin.
    room: Room,
}

impl Seat {
    /// Builds an empty cabin for a sample `rate`.
    pub fn new(rate: f32) -> Self {
        Self {
            room: Room::new(rate, &CABIN),
        }
    }

    /// Renders one frame: the `ships` brought down to [`SEAT`] as far as the ears are in the
    /// `cabin`, from 0 to 1, with the reflections of the cabin of them and of what the one-shot
    /// sounds `sent` it.
    pub fn frame(&mut self, ships: [f32; 2], sent: f32, cabin: f32) -> [f32; 2] {
        let gain = 1.0 - (1.0 - SEAT) * cabin.clamp(0.0, 1.0);
        let inside = 0.5 * (ships[0] + ships[1]) * SEAT * cabin + sent;
        let echo = self.room.frame(inside);
        [ships[0] * gain + echo[0], ships[1] * gain + echo[1]]
    }
}
