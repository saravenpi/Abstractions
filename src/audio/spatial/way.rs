//! The medium a sound crosses on its way to the ears: the air, the water, or the surface between
//! them, with how fast it carries sound, how it spreads, and how much of the high end it leaves.

use super::air::{Absorb, Air};
use super::tune::{CROSS, DENSE_CAP, SEA_DEPTH, WATER_SOUND, WET_EAR};

/// The medium a sound crosses on its way to the ears.
pub struct Way {
    /// Speed of travel in metres per second.
    pub sound: f32,
    /// Speed of sound at the ears, which sets how late the far ear is.
    pub ear: f32,
    /// Pressure factor of the medium, and of a crossing of the water surface.
    pub gain: f32,
    /// Corner in hertz the crossing and a wet ear leave.
    pub corner: f32,
    /// Share of the bearing the ears keep.
    pub width: f32,
    /// Whether the sound spreads as in a sea.
    pub sea: bool,
    /// The absorption of the air on the way.
    pub absorb: Absorb,
}

impl Way {
    /// Returns the way through `air` for an ear and a source each wet or dry.
    pub fn of(air: &Air, (ear_wet, source_wet): (bool, bool)) -> Self {
        let (ear, width, heard) = match ear_wet {
            true => (WATER_SOUND, WET_EAR.1, WET_EAR.0),
            false => (air.sound, 1.0, f32::INFINITY),
        };
        let pushed = air.density.min(DENSE_CAP);
        let (sound, gain, corner, absorb) = match (ear_wet, source_wet) {
            (true, true) => (WATER_SOUND, 1.0, heard, Absorb::NONE),
            (false, false) => (air.sound, pushed, heard, air.absorb),
            _ => (air.sound, pushed * CROSS.0, heard.min(CROSS.1), air.absorb),
        };
        let sea = ear_wet && source_wet;
        Self {
            sound,
            ear,
            gain,
            corner,
            width,
            sea,
            absorb,
        }
    }

    /// Returns the gain at `metres` of a source of `reach`: `1 / r` past the reach, and in a sea
    /// `1 / sqrt(r)` past its depth.
    pub fn level(&self, metres: f32, reach: f32) -> f32 {
        let near = reach.max(1.0e-3);
        let edge = SEA_DEPTH.max(near);
        match self.sea && metres > edge {
            true => self.gain * near / edge * (edge / metres).sqrt(),
            false => self.gain * near / metres.max(near),
        }
    }

    /// Returns the corner of the low-pass of `metres` of this way.
    pub fn corner(&self, metres: f32) -> f32 {
        self.absorb.corner(metres).min(self.corner)
    }
}
