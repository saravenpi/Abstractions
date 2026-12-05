//! The body of the robot heard from inside: a soft, low pump that beats while the robot is near
//! falling, faster and louder as it nears 0, the whine of its power going down when it falls, the
//! hum of the repair station while it works, a tone that rises with the health it gives back, and
//! a rising chime when the station has made it whole.

mod sense;
#[cfg(test)]
mod tests;
pub mod tune;

pub(super) use sense::plugin;

use super::dsp::filter::{Lag, glide};
use super::dsp::osc::{Phasor, sine};
use crate::condition::tune::CRITICAL;
use tune::{
    BEAT_GAP, BEAT_LEVEL, BEAT_PERIOD, CHIME, CHIME_HZ, CHIME_LEVEL, DUB, HUM_DEPTH, HUM_FIFTH,
    HUM_HZ, HUM_LEVEL, HUM_RISE, HUM_SWAY, HUM_SWELL, THUMP_DECAY, THUMP_DROP, THUMP_HZ,
    THUMP_SWEEP, WHINE, WHINE_HZ, WHINE_LEVEL, WHOLE,
};

/// What the body sounds follow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VitalsCtl {
    /// Health of the robot, from 0 to 1.
    pub health: f32,
    /// 1 while the repair station works on the robot, 0 otherwise.
    pub mending: f32,
}

/// The body voices.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vitals {
    /// Seconds into the present beat.
    clock: f32,
    /// Seconds since the health reached 0, while it stays there.
    down: f32,
    /// Phase of the whine of the power going down.
    whine: Phasor,
    /// Phase of the tone of the thump.
    thump: Phasor,
    /// The tones of the hum: the root and its fifth.
    hum: [Phasor; 2],
    /// The slow sway of the hum.
    sway: Phasor,
    /// How far the hum has swelled in, from 0 to 1.
    swell: Lag,
    /// Whether the station mended the robot when last heard.
    mended: bool,
    /// Seconds since the chime of a finished repair began, while it rings.
    chime: Option<f32>,
    /// Phases of the two notes of the chime.
    bell: [Phasor; 2],
    /// Per-sample coefficient of the swell.
    k: f32,
    /// Sample rate in hertz.
    rate: f32,
}

/// Returns how near the robot at `health` is to falling, from 0 at [`CRITICAL`] and above to 1
/// at 0.
pub fn danger(health: f32) -> f32 {
    ((CRITICAL - health) / CRITICAL).clamp(0.0, 1.0)
}

impl Vitals {
    /// Builds silent body voices for a sample rate.
    pub fn new(rate: f32) -> Self {
        Self {
            clock: 0.0,
            down: 0.0,
            whine: Phasor(0.0),
            thump: Phasor(0.0),
            hum: [Phasor(0.0), Phasor(0.31)],
            sway: Phasor(0.0),
            swell: Lag(0.0),
            mended: false,
            chime: None,
            bell: [Phasor(0.0); 2],
            k: glide(HUM_SWELL, rate),
            rate,
        }
    }

    /// Returns one sample of the pump: a beat and a softer second beat [`BEAT_GAP`] later, each a
    /// low thump that drops in pitch and dies away, coming faster as the robot nears 0.
    fn pump(&mut self, health: f32) -> f32 {
        if health >= CRITICAL || health <= 0.0 {
            self.clock = 0.0;
            return 0.0;
        }
        let near = danger(health);
        let period = BEAT_PERIOD.0 + (BEAT_PERIOD.1 - BEAT_PERIOD.0) * near;
        self.clock = (self.clock + 1.0 / self.rate) % period;
        let second = self.clock >= BEAT_GAP;
        let since = self.clock - [0.0, BEAT_GAP][usize::from(second)];
        let fall = (-since / THUMP_SWEEP).exp();
        let hz = THUMP_HZ * (1.0 + THUMP_DROP * fall);
        let tone = sine(self.thump.tick(hz / self.rate));
        let accent = [1.0, DUB][usize::from(second)];
        let level = BEAT_LEVEL.0 + (BEAT_LEVEL.1 - BEAT_LEVEL.0) * near;
        tone * (-since / THUMP_DECAY).exp() * accent * level
    }

    /// Returns one sample of the hum of the repair station, at a pitch that rises with `health`.
    fn hum(&mut self, ctl: &VitalsCtl) -> f32 {
        let swell = self.swell.settle(ctl.mending.clamp(0.0, 1.0), self.k);
        if swell <= 0.0 {
            return 0.0;
        }
        let step = HUM_HZ * (1.0 + HUM_RISE * ctl.health.clamp(0.0, 1.0)) / self.rate;
        let [root, fifth] = &mut self.hum;
        let tone = sine(root.tick(step)) + HUM_FIFTH * sine(fifth.tick(step * 1.5));
        let sway = 1.0 - 0.5 * HUM_DEPTH * (1.0 + sine(self.sway.tick(HUM_SWAY / self.rate)));
        tone * sway * swell * HUM_LEVEL
    }

    /// Returns one sample of the power going down once the health reaches 0: a whine that falls
    /// from [`WHINE_HZ`]'s first pitch to its second over [`WHINE`] seconds and dies with it.
    fn power_down(&mut self, health: f32) -> f32 {
        if health > 0.0 {
            self.down = 0.0;
            return 0.0;
        }
        self.down += 1.0 / self.rate;
        let t = (self.down / WHINE).min(1.0);
        let hz = WHINE_HZ.0 * (WHINE_HZ.1 / WHINE_HZ.0).powf(t);
        let tone = sine(self.whine.tick(hz / self.rate));
        tone * (1.0 - t) * (1.0 - t) * WHINE_LEVEL
    }

    /// Returns one sample of the chime of a finished repair: when the station stops on a whole
    /// robot, two notes rise a fifth, the second starting as the first dies and ringing longer.
    fn chime(&mut self, ctl: &VitalsCtl) -> f32 {
        let mending = ctl.mending > 0.5;
        if self.mended && !mending && ctl.health >= WHOLE {
            self.chime = Some(0.0);
            self.bell = [Phasor(0.0); 2];
        }
        self.mended = mending;
        let Some(t) = self.chime else {
            return 0.0;
        };
        self.chime = Some(t + 1.0 / self.rate).filter(|t| *t < CHIME.1 * 6.0);
        let first = sine(self.bell[0].tick(CHIME_HZ / self.rate)) * (-t / CHIME.0).exp();
        let late = t - CHIME.0;
        let second = match late >= 0.0 {
            true => sine(self.bell[1].tick(1.5 * CHIME_HZ / self.rate)) * (-late / CHIME.1).exp(),
            false => 0.0,
        };
        (first + second) * CHIME_LEVEL
    }

    /// Renders one mono sample of the body.
    pub fn frame(&mut self, ctl: &VitalsCtl) -> f32 {
        let body = self.pump(ctl.health) + self.power_down(ctl.health);
        body + self.hum(ctl) + self.chime(ctl)
    }
}
