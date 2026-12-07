//! The voices of animals, built from their bodies: a source through a tract, then the air.
//!
//! Each call follows the source-filter model of animal voices. The source is the organ the body has:
//! vocal folds that pulse with jitter and shimmer and, when strained, subharmonics and chaos; a syrinx
//! that sweeps a pure tone; a file whose teeth ring a shell; or breath alone, a hiss or a snort. The
//! filter is the vocal tract, three formants spaced by its length, so a long body or a long neck sounds
//! big whatever its pitch (Fitch 1997, <https://doi.org/10.1121/1.421048>). A call from under water loses
//! nearly everything the surface reflects; the way to the ear, distance and air, is the spatial path's.
//!
//! Each species has a calm voice and an angry one. A big animal roars in layers: it draws breath, then
//! the low body of its folds with the grit of a growl in them, and a high, rough scream over them, and
//! it blows the breath out after; a predator rumbles and huffs at rest and lowers its larynx further
//! when it threatens.
//!
//! A pool of a few voices sounds the calls. Contact calls take turns: no more than [`tune::CHORUS`] at
//! once, and an animal does not start over another of its species that has just begun, so a dawn
//! chorus is a scene of answers and not a wall of noise. Alarms, threats and cries of pain never wait:
//! with no voice free they take the place of the contact call the ears hear least, or of an urgent
//! call quieter than themselves, which fades out in a few milliseconds before it gives way.

mod folds;
mod larynx;
mod notes;
mod plan;
mod pulses;
mod shape;
mod tract;
pub mod tune;
mod voice;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_cost;

pub(super) use plan::{Plan, plan};
#[cfg(test)]
pub(super) use shape::Source;

use bevy::math::Quat;

use super::call::Call;
use super::dsp::rand::Rand;
use super::spatial::Spot;
use shape::urgent;
use tune::{CHORUS, THROATS, TURN};
use voice::Throat;

/// Seed of the small variations between two calls of the same animal.
const SEED: u64 = 0x7A0A_75E5;

/// The voices of the animals in earshot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Throats {
    /// The voices.
    voices: [Throat; THROATS],
    /// The voice print of the species each voice sounds, and whether its call is urgent.
    who: [(u8, bool); THROATS],
    /// How loud the ears hear each voice at its peak: its gain through the air and the body.
    loud: [f32; THROATS],
    /// Source of the variations.
    rand: Rand,
    /// What the last frame sent the room round the ears, for its reflections.
    pub(in crate::audio) sent: f32,
}

impl Throats {
    /// Builds a silent pool for a sample `rate`.
    pub fn new(rate: f32) -> Self {
        Self {
            voices: std::array::from_fn(|i| {
                Throat::new(
                    0x85EB_CA6B_u32.wrapping_mul(i as u32 + 1),
                    rate,
                    Plan::SILENT,
                )
            }),
            who: [(0, false); THROATS],
            loud: [0.0; THROATS],
            rand: Rand::new(SEED, 0),
            sent: 0.0,
        }
    }

    /// Returns the voice a call heard as `loud` may take: the call that can wait which the ears hear
    /// least, else the urgent call quieter than it which they hear least. A voice already handing
    /// over is not taken twice.
    fn steal(&self, loud: f32) -> Option<usize> {
        let rank = |i: &usize| (self.who[*i].1, self.loud[*i]);
        (0..THROATS)
            .filter(|i| !self.voices[*i].idle() && !self.voices[*i].handing())
            .filter(|i| !self.who[*i].1 || self.loud[*i] < loud)
            .min_by(|a, b| {
                let ((x, p), (y, q)) = (rank(a), rank(b));
                x.cmp(&y).then(p.total_cmp(&q))
            })
    }

    /// Returns the voice `call`, heard as `loud`, may take, or nothing when it must let others finish.
    fn slot(&self, call: &Call, loud: f32) -> Option<usize> {
        let pressing = urgent(call.cry);
        let live = |i: &usize| !self.voices[*i].idle();
        if !pressing {
            let calm = (0..THROATS)
                .filter(live)
                .filter(|i| !self.who[*i].1)
                .count();
            let begun = |i: usize| {
                let v = &self.voices[i];
                self.who[i].0 == call.voice.print && v.at < TURN * v.plan.seconds()
            };
            if calm >= CHORUS || (0..THROATS).filter(live).any(begun) {
                return None;
            }
        }
        let free = self.voices.iter().position(Throat::idle);
        free.or_else(|| if pressing { self.steal(loud) } else { None })
    }

    /// Starts `call` heard as `spot` says, if a voice can take it.
    pub fn play(&mut self, call: Call, spot: &Spot) {
        let plan = plan(&call, &mut self.rand);
        let loud = plan.gain * (spot.air + spot.body);
        let Some(i) = self.slot(&call, loud) else {
            return;
        };
        let seed = self.rand.unit();
        self.voices[i].take(plan, spot, seed);
        self.who[i] = (call.voice.print, urgent(call.cry));
        self.loud[i] = loud;
    }

    /// Turns every call with the head, whose turn is `head` now, for a sample `rate`.
    pub fn turn(&mut self, head: Quat, rate: f32) {
        for voice in self.voices.iter_mut().filter(|voice| !voice.idle()) {
            voice.ear.turn(head, rate);
        }
    }

    /// Returns true while any animal calls.
    pub fn busy(&self) -> bool {
        self.voices.iter().any(|voice| !voice.idle())
    }

    /// Returns how many animals call now.
    #[cfg(test)]
    pub fn sounding(&self) -> usize {
        self.voices.iter().filter(|voice| !voice.idle()).count()
    }

    /// Renders one stereo frame, and keeps what of it the room round the ears sends back.
    pub fn frame(&mut self) -> [f32; 2] {
        let mut sent = 0.0;
        let sum = self.voices.iter_mut().fold([0.0; 2], |sum, voice| {
            let sample = voice.frame();
            let [left, right] = voice.ear.frame(sample, sample);
            sent += 0.5 * (left + right) * voice.ear.room();
            [sum[0] + left, sum[1] + right]
        });
        self.sent = sent;
        sum
    }
}
