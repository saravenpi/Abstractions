//! The larynx of a call in three layers: the folds of the body, the grit of a growl in them, and the
//! scream over them.
//!
//! The grit is noise let through only while the folds stand open, one burst each period: the rattle of
//! vocal fry under a growl. It joins the body before the tract, which shapes it as it shapes the voice.
//! The scream is a second train of pulses, two and a half to four times higher and far rougher, that
//! swells in once the roar has opened and rings a broad resonance of its own: a throat strained short,
//! not the long tract of the body, which would swallow it. Both cost nothing in a call without them.

use super::folds::{Folds, Push};
use super::tune::{SCREAM_BREATH, SCREAM_DIRECT, SCREAM_Q, SCREAM_ROUGH, SCREAM_SWELL};
use crate::audio::dsp::filter::Svf;
use crate::audio::dsp::rand::Noise;
use crate::audio::voice::Heft;
use crate::render::smoothstep;

/// The larynx of one voice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Larynx {
    /// The folds of the body.
    folds: Folds,
    /// The folds of the scream.
    shriek: Folds,
    /// The resonance the scream rings.
    ring: Svf,
    /// Sample rate in hertz.
    rate: f32,
}

impl Larynx {
    /// Returns a larynx at rest for a call of `heft` at the sample `rate`, its chaos seeded by `seed`,
    /// 0 to 1.
    pub fn new(seed: f32, heft: &Heft, rate: f32) -> Self {
        let mut ring = Svf::default();
        ring.tune(heft.ring, SCREAM_Q, rate);
        Self {
            folds: Folds::new(seed),
            shriek: Folds::new(1.0 - seed),
            ring,
            rate,
        }
    }

    /// Returns one sample of the body with its grit, and one of the scream, for `push`, `u` into a
    /// note of a call of `heft`.
    pub fn tick(&mut self, push: &Push, heft: &Heft, u: f32, noise: &mut Noise) -> (f32, f32) {
        let body = self.folds.tick(push, self.rate, noise);
        let grit = match heft.grit > 0.0 {
            true => heft.grit * noise.tick() * self.folds.open(),
            false => 0.0,
        };
        (body + grit, self.scream(push, heft, u, noise))
    }

    /// Returns one sample of the scream of a call of `heft` over the body `push` drives, `u` into its
    /// note: silent in a call with no scream.
    fn scream(&mut self, push: &Push, heft: &Heft, u: f32, noise: &mut Noise) -> f32 {
        if heft.scream <= 0.0 {
            return 0.0;
        }
        let high = Push {
            hz: push.hz * heft.ratio,
            rough: (push.rough + SCREAM_ROUGH).min(1.0),
            breath: SCREAM_BREATH,
            second: 0.0,
        };
        let x = self.shriek.tick(&high, self.rate, noise);
        let swell = smoothstep(SCREAM_SWELL.0, SCREAM_SWELL.1, u);
        heft.scream * swell * (self.ring.band(x) + SCREAM_DIRECT * x)
    }
}
