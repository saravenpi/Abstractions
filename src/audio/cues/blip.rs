//! The recipe of one blip: what it is made of, how high, how long and how loud.

/// What a blip is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wave {
    /// A pure sine.
    Sine,
    /// A sine with a little second harmonic: rounder, easier to hear on small speakers.
    Soft,
    /// Noise through a band-pass at the `from` frequency.
    Noise,
}

/// The recipe of one blip.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blip {
    /// Waveform.
    pub wave: Wave,
    /// Frequency in hertz at the start.
    pub from: f32,
    /// Frequency in hertz at the end, reached by an even glide. Noise ignores it.
    pub to: f32,
    /// Length in seconds.
    pub seconds: f32,
    /// Fade-in time in seconds.
    pub attack: f32,
    /// Seconds to wait before starting.
    pub delay: f32,
    /// Peak level.
    pub gain: f32,
    /// True for a sound that grows until its end instead of dying away.
    pub swell: bool,
}

impl Blip {
    /// A soft 440 Hz tone of a tenth of a second, the base other blips override.
    pub const BASE: Blip = Blip {
        wave: Wave::Soft,
        from: 440.0,
        to: 440.0,
        seconds: 0.1,
        attack: 0.004,
        delay: 0.0,
        gain: 0.15,
        swell: false,
    };

    /// Returns the peak level of the blip played from `from` hertz: its gain, and for noise the lift
    /// that brings a narrow low band up to the level of a tone.
    pub fn peak(&self, from: f32) -> f32 {
        match self.wave {
            Wave::Noise => self.gain * 2.5 * (1000.0 / from.max(1.0)).sqrt().min(4.0),
            _ => self.gain,
        }
    }
}
