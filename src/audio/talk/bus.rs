//! The lines between the game and the audio thread that carry the voices of the other players:
//! per line the decoded speech in a ring and how it is heard, in atomic cells.

use std::sync::atomic::{AtomicU32, Ordering};

use super::ring::Ring;
use super::tune::{LINES, RING};
use crate::audio::spatial::{SPOT, Spot};

/// How a voice reaches the ears.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Way {
    /// Through the air, placed where the speaker stands, and through touching bodies.
    #[default]
    Air,
    /// On the suit radio, in both ears.
    Radio,
}

/// How one line is heard, as the game works it out from where the two players are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Heard {
    /// How the voice comes.
    pub way: Way,
    /// Where it comes from through the air, and the share touching bodies carry, in `body`.
    pub spot: Spot,
    /// Level of the static on the radio, in full scale.
    pub hiss: f32,
    /// Gain of the speaker: the volume set for them, nothing when muted.
    pub gain: f32,
    /// Share of the highs a voice through the air keeps, from the speed of sound there.
    pub timbre: f32,
}

impl Default for Heard {
    /// Silent.
    fn default() -> Self {
        Self {
            way: Way::Air,
            spot: Spot::FLAT,
            hiss: 0.0,
            gain: 0.0,
            timbre: 1.0,
        }
    }
}

/// Number of cells of a [`Heard`].
const CELLS: usize = SPOT + 4;

/// One voice on its way: its speech and how it is heard.
#[derive(Debug)]
pub struct Line {
    /// The decoded speech, mono at the rate of the mixer.
    pub ring: Ring,
    /// Bits of each field of the [`Heard`] of the line.
    cells: [AtomicU32; CELLS],
}

impl Line {
    /// Returns an empty, silent line.
    fn new() -> Self {
        let line = Self {
            ring: Ring::new(RING),
            cells: std::array::from_fn(|_| AtomicU32::new(0)),
        };
        line.publish(&Heard::default());
        line
    }

    /// Stores how the line is heard.
    pub fn publish(&self, heard: &Heard) {
        let way = f32::from(u8::from(heard.way == Way::Radio));
        let tail = [way, heard.hiss, heard.gain, heard.timbre];
        let values = heard.spot.to_array().into_iter().chain(tail);
        for (cell, value) in self.cells.iter().zip(values) {
            cell.store(value.to_bits(), Ordering::Relaxed);
        }
    }

    /// Returns how the line is heard.
    pub fn read(&self) -> Heard {
        let at = |i: usize| f32::from_bits(self.cells[i].load(Ordering::Relaxed));
        let way = match at(SPOT) > 0.5 {
            true => Way::Radio,
            false => Way::Air,
        };
        Heard {
            way,
            spot: Spot::from_array(std::array::from_fn(at)),
            hiss: at(SPOT + 1),
            gain: at(SPOT + 2),
            timbre: at(SPOT + 3),
        }
    }
}

/// Every line, and the volume of the voices.
#[derive(Debug)]
pub struct Bus {
    /// The lines.
    pub lines: [Line; LINES],
    /// Bits of the `f32` volume of the voices, from the settings.
    volume: AtomicU32,
}

impl Default for Bus {
    /// Every line empty, at full volume.
    fn default() -> Self {
        Self {
            lines: std::array::from_fn(|_| Line::new()),
            volume: AtomicU32::new(1.0_f32.to_bits()),
        }
    }
}

impl Bus {
    /// Stores the volume of the voices, from 0 to 1.
    pub fn set_volume(&self, volume: f32) {
        let volume = if volume.is_finite() {
            volume.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.volume.store(volume.to_bits(), Ordering::Relaxed);
    }

    /// Returns the volume of the voices.
    pub fn volume(&self) -> f32 {
        f32::from_bits(self.volume.load(Ordering::Relaxed))
    }
}
