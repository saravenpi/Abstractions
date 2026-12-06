//! Footsteps: a small pool of voices, one per footfall being heard. Every step is synthesised
//! from the ground under the foot, the speed and the mass it strikes with and the weight it
//! carries, turned a little its own way, and carried to the listener by the spatial path: late by
//! its distance over the speed of sound, spread as `1 / r`, dulled by the air.
//!
//! The model follows the footstep chapter of Farnell, "Designing Sound" (MIT Press, 2010): a
//! step is a heel strike, a roll and a toe, each exciting a model of the ground, and Turchet,
//! "Footstep sounds synthesis: design, implementation, and evaluation of foot-floor interactions,
//! surface materials, shoe types, and walkers' features", Applied Acoustics 107, 2016:
//! https://doi.org/10.1016/j.apacoust.2015.05.013

mod grain;
mod material;
mod sweep;
pub(super) mod tune;
mod voice;

use bevy::math::Quat;
use material::effort;
use tune::{FEET, LOAD_REF, MASS_REF, ROLL_STRAY, STRAY, TICK};
use voice::{Shape, Tread};

use super::cue::AudioCue;
use super::dsp::rand::Rand;
use super::spatial::Spot;
use super::step::{Contact, Step};

/// Footfalls that can sound at once. One more takes the voice nearest its end.
const VOICES: usize = 8;

/// The pool of footfall voices.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Treads {
    /// The voices.
    voices: [Tread; VOICES],
    /// Source of the turn of each step.
    rand: Rand,
    /// Sample rate in hertz.
    rate: f32,
    /// What the last frame sent the room round the ears, for its reflections.
    sent: f32,
}

impl Treads {
    /// Builds a silent pool for a sample rate.
    pub fn new(rate: f32) -> Self {
        Self {
            voices: std::array::from_fn(|i| {
                Tread::new(0x7EAD_5EED ^ (i as u32 + 1).wrapping_mul(0x9E37_79B9), rate)
            }),
            rand: Rand::new(0x0F00_7FA1, 0),
            rate,
            sent: 0.0,
        }
    }

    /// Returns the samples until `step` arrives `delay` seconds late, until its toe lands and
    /// until it lifts: not before the wet sweep of the foot going in is over.
    fn times(&mut self, step: &Step, delay: f32) -> (u32, u32, u32) {
        let roll = step.roll * self.rand.range(1.0 - ROLL_STRAY, 1.0 + ROLL_STRAY);
        let toe = match step.contact {
            Contact::Stride => (roll * self.rate) as u32 + 1,
            _ => 0,
        };
        let late = step.lift.max(roll).max(material::ground(step).wet.2);
        let lift = (late * self.rate) as u32 + 1;
        ((delay * self.rate) as u32 + 1, toe, lift)
    }

    /// Works out how `step` sounds this time: its turn, its levels from the physics of the
    /// strike, and its way to the listener from `spot`. The listener's own feet, which the body
    /// carries, are heard a little to the side of each foot; a landing and a slide, on both feet,
    /// in the middle.
    fn shape(&mut self, step: &Step, spot: &Spot) -> Shape {
        let foot = match (step.contact, step.left) {
            (Contact::Stride, true) => -1.0,
            (Contact::Stride, false) => 1.0,
            _ => 0.0,
        };
        let pitch = self.rand.range(1.0 - STRAY.0, 1.0 + STRAY.0) * (1.0 + FEET.0 * foot);
        let level = self.rand.range(STRAY.1, 1.0) * (1.0 + FEET.2 * foot);
        let hard = ((step.force - TICK.0) / (1.0 - TICK.0)).clamp(0.0, 1.0);
        let (push, peak) = effort(step, level);
        let own = if spot.body > 0.0 { FEET.1 * foot } else { 0.0 };
        Shape {
            pitch: (pitch, pitch * (MASS_REF / step.mass.max(1.0)).sqrt()),
            push,
            grains: (step.load.max(0.0) / LOAD_REF, peak),
            spread: self.rand.unit(),
            times: self.times(step, spot.delay),
            spot: Spot {
                side: (spot.side + own).clamp(-1.0, 1.0),
                ..*spot
            },
            tick: TICK.3 * hard * push * f32::from(u8::from(step.contact == Contact::Landing)),
        }
    }

    /// Starts `step` heard as `spot` says on a free voice, or on the one nearest its end. A step
    /// under the floor of hearing, such as someone else's in a vacuum, is not played.
    pub fn play(&mut self, step: &Step, spot: &Spot) {
        if !spot.heard() {
            return;
        }
        let shape = self.shape(step, spot);
        if let Some(voice) = self.voices.iter_mut().min_by_key(|voice| voice.left()) {
            voice.start(step, shape);
        }
    }

    /// Plays `cue` heard as `spot` says, if it is a footfall.
    pub fn hear(&mut self, cue: AudioCue, spot: &Spot) {
        if let AudioCue::Footstep(step) = cue {
            self.play(&step, spot);
        }
    }

    /// Turns every footfall of someone else with the head, whose turn is `head` now: the
    /// listener's own feet move with the body and stay put.
    pub fn turn(&mut self, head: Quat) {
        let rate = self.rate;
        for voice in self.voices.iter_mut().filter(|voice| voice.left() > 0) {
            voice.ear.turn(head, rate);
        }
    }

    /// Returns what the last frame sent the room round the ears: the steps heard in the habitat ring
    /// in its hall.
    pub fn sent(&self) -> f32 {
        self.sent
    }

    /// Renders one stereo frame.
    pub fn frame(&mut self) -> [f32; 2] {
        let mut sent = 0.0;
        let sum = self.voices.iter_mut().fold([0.0; 2], |sum, voice| {
            let [left, right] = voice.frame();
            sent += 0.5 * (left + right) * voice.shape.spot.room;
            [sum[0] + left, sum[1] + right]
        });
        self.sent = sent;
        sum
    }
}
