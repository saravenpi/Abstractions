//! The radio of the suit as pure signal: a telephone band, a compressor, the click and hiss of
//! the squelch at each end of a call, and static. Each piece runs one sample at a time.

use super::tune::{BAND, BAND_Q, CLICK, HISS_CLOSE, HISS_OPEN, SQUEEZE};
use crate::audio::dsp::filter::{Svf, glide};
use crate::audio::dsp::rand::Noise;

/// A band-pass: a high-pass at the low corner of [`BAND`], then a low-pass at its high corner,
/// each of the second order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    /// The edge that takes the lows.
    high: Svf,
    /// The edge that takes the highs.
    low: Svf,
}

impl Band {
    /// Returns the band of the radio at a sample `rate`.
    pub fn new(rate: f32) -> Self {
        let mut high = Svf::default();
        let mut low = Svf::default();
        high.tune(BAND.0, BAND_Q, rate);
        low.tune(BAND.1, BAND_Q, rate);
        Self { high, low }
    }

    /// Runs one sample through the band.
    pub fn run(&mut self, x: f32) -> f32 {
        let (under, around) = self.high.run(x);
        self.low.low(x - under - around)
    }
}

/// A compressor: loud speech is turned down so a whisper and a shout come out closer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Squeeze {
    /// The level the input has been at lately.
    level: f32,
    /// Coefficient of the level rising.
    rise: f32,
    /// Coefficient of the level falling.
    fall: f32,
}

impl Squeeze {
    /// Returns a compressor at rest for a sample `rate`.
    pub fn new(rate: f32) -> Self {
        Self {
            level: 0.0,
            rise: glide(SQUEEZE.2, rate),
            fall: glide(SQUEEZE.3, rate),
        }
    }

    /// Runs one sample through the compressor.
    pub fn run(&mut self, x: f32) -> f32 {
        let (start, ratio, _, _, makeup) = SQUEEZE;
        let k = if x.abs() > self.level {
            self.rise
        } else {
            self.fall
        };
        self.level += k * (x.abs() - self.level);
        let over = (self.level / start).max(1.0);
        x * over.powf(1.0 / ratio - 1.0) * makeup
    }
}

/// Returns the level of the click and of the hiss of the squelch `age` seconds after it opened,
/// or after it closed when `closing`.
pub fn squelch(age: f32, closing: bool) -> (f32, f32) {
    let fade = |(seconds, level): (f32, f32)| level * (1.0 - age / seconds).clamp(0.0, 1.0);
    let hiss = if closing { HISS_CLOSE } else { HISS_OPEN };
    (fade(CLICK), fade(hiss))
}

/// The radio of one line: the band, the compressor and a source of noise.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Radio {
    /// The band of the speech and of what rides with it.
    band: Band,
    /// The compressor of the speech.
    squeeze: Squeeze,
    /// The noise of the static and of the squelch.
    noise: Noise,
}

impl Radio {
    /// Returns a radio for a sample `rate`, its noise seeded by `seed`.
    pub fn new(rate: f32, seed: u32) -> Self {
        Self {
            band: Band::new(rate),
            squeeze: Squeeze::new(rate),
            noise: Noise::new(seed),
        }
    }

    /// Runs one sample of speech `x` with static at `hiss` and the squelch at `(click, rush)`: the
    /// compressed speech and the noise, all through the band.
    pub fn run(&mut self, x: f32, hiss: f32, (click, rush): (f32, f32)) -> f32 {
        let noise = self.noise.tick();
        let crack = if noise > 0.0 { click } else { -click };
        let speech = self.squeeze.run(x);
        self.band.run(speech + noise * (hiss + rush) + crack)
    }
}
