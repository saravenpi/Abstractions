//! The two ears, on the audio thread: one sound in, a stereo frame out, for headphones and for
//! speakers alike.
//!
//! The way to the head is a low-pass at the corner of the spot. Then the outer ear: a gentle shelf
//! takes some of the highs of a sound from behind. The pan is equal power, the same level ahead
//! on both ears, leaning to the near ear as the sound goes to one side. The far ear hears it a
//! little later, by the time sound takes round the head, and through the shadow of the head, a
//! low-pass that closes as the sound goes to the side. What the body carries comes in after all
//! of it, the same in both ears. A voice costs about 25 floating point operations per sample.
//!
//! A sound with a place in the world keeps that place while the head turns: every block the mixer
//! turns its ear with the head, and the gains and the gap glide there, so a turn never clicks.

use std::f32::consts::{FRAC_PI_4, SQRT_2};

use bevy::math::Quat;

use super::spot::Spot;
use super::tune::{GAP, HEAD, LEAN, REAR, SHADOW_HZ, TURN};
use crate::audio::dsp::filter::{Lag, glide, pole};

/// Mask that wraps an index into the line to the far ear.
const MASK: usize = GAP - 1;

/// Returns the seconds the far ear hears a sound from `side` later than the near one, where
/// sound travels at `sound` metres per second: Woodworth's law for a round head.
pub fn around(side: f32, sound: f32) -> f32 {
    let angle = side.abs().min(1.0).asin();
    HEAD / sound * (angle + angle.sin())
}

/// What one sound becomes at the two ears.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ear {
    /// Gains of the air into the left and the right ear, smoothed.
    gains: [Lag; 2],
    /// What the gains move toward.
    goal: [f32; 2],
    /// Coefficient of the smoothing of the gains and of the gap: 1 for a sound placed once.
    glide: f32,
    /// The low-pass of the way, and its coefficient.
    way: (Lag, f32),
    /// The shelf of the outer ear: its low part, its coefficient and the share of the highs kept.
    rear: (Lag, f32, f32),
    /// The shadow of the head on the far ear, and its coefficient.
    shadow: (Lag, f32),
    /// The sound on its way round the head to the far ear.
    line: [f32; GAP],
    /// Where the next sample is written.
    at: usize,
    /// Samples the far ear hears it later, smoothed, and what that moves toward.
    late: (Lag, f32),
    /// The far ear: 0 the left, 1 the right.
    far: usize,
    /// How the sound reaches the ears, as last aimed: its direction in the world turns it.
    spot: Spot,
}

impl Ear {
    /// Builds an ear that hears nothing yet, whose gains glide by `glide` each sample: 1 for a
    /// sound placed once and never moved.
    pub const fn new(glide: f32) -> Self {
        Self {
            gains: [Lag(0.0); 2],
            goal: [0.0; 2],
            glide,
            way: (Lag(0.0), 1.0),
            rear: (Lag(0.0), 1.0, 1.0),
            shadow: (Lag(0.0), 1.0),
            line: [0.0; GAP],
            at: 0,
            late: (Lag(0.0), 0.0),
            far: 1,
            spot: Spot::FLAT,
        }
    }

    /// Aims the ear at `spot` for a sample `rate`, keeping what is already on its way: for a
    /// source that moves.
    pub fn aim(&mut self, spot: &Spot, rate: f32) {
        let side = spot.side.clamp(-1.0, 1.0);
        let (right, left) = (FRAC_PI_4 * (1.0 + LEAN * side)).sin_cos();
        self.goal = [SQRT_2 * left * spot.air, SQRT_2 * right * spot.air];
        self.spot = *spot;
        self.way.1 = pole(spot.corner, rate);
        let behind = (-spot.front).clamp(0.0, 1.0);
        self.rear = (self.rear.0, pole(REAR.0, rate), 1.0 - REAR.1 * behind);
        self.shadow.1 = pole(SHADOW_HZ / (side * side).max(1.0e-6), rate);
        self.late.1 = (around(side, spot.sound) * rate).clamp(0.0, (GAP - 2) as f32);
        self.far = usize::from(side <= 0.0);
    }

    /// Places the ear at `spot` at once, with nothing on its way: for a sound that starts now.
    pub fn place(&mut self, spot: &Spot, rate: f32) {
        *self = Self::new(self.glide);
        self.aim(spot, rate);
        self.gains = self.goal.map(Lag);
        self.late.0 = Lag(self.late.1);
    }

    /// Turns the ear with the head, whose turn is `head` now, for a sample `rate`: a sound with a
    /// direction in the world stays where it is while the head turns, and its gains and its gap
    /// glide there over [`TURN`] at most. A flat sound and one the body holds do not move.
    pub fn turn(&mut self, head: Quat, rate: f32) {
        let width = self.spot.dir.length();
        if width <= 0.0 {
            return;
        }
        let toward = head.inverse() * self.spot.dir;
        let spot = Spot {
            side: toward.x,
            front: -toward.z / width,
            ..self.spot
        };
        self.glide = self.glide.min(glide(TURN, rate));
        self.aim(&spot, rate);
    }

    /// Returns the share of the sound the room around the ears sends back as reflections.
    pub fn room(&self) -> f32 {
        self.spot.room
    }

    /// Returns the sample at the far ear now: the sound as it was `late` samples ago, through
    /// the shadow of the head.
    fn round(&mut self) -> f32 {
        let late = self.late.0.to(self.late.1, self.glide);
        let whole = late as usize;
        let part = late - whole as f32;
        let near = (self.at + GAP - whole) & MASK;
        let before = (near + GAP - 1) & MASK;
        let delayed = self.line[near] * (1.0 - part) + self.line[before] * part;
        self.shadow.0.to(delayed, self.shadow.1)
    }

    /// Renders one stereo frame of a sound whose share through the air is `air` and whose share
    /// through the body is `body`.
    pub fn frame(&mut self, air: f32, body: f32) -> [f32; 2] {
        let heard = self.way.0.to(air, self.way.1);
        let low = self.rear.0.to(heard, self.rear.1);
        let shelved = low + self.rear.2 * (heard - low);
        self.line[self.at] = shelved;
        let round = self.round();
        self.at = (self.at + 1) & MASK;
        let (glide, goal) = (self.glide, self.goal);
        let gains = [0, 1].map(|i| self.gains[i].to(goal[i], glide));
        let inner = body * self.spot.body;
        let mut out = [shelved * gains[0] + inner, shelved * gains[1] + inner];
        out[self.far] = round * gains[self.far] + inner;
        out
    }
}
