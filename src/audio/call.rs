//! The call of an animal as a one-shot cue: its voice, why it calls and who calls. Where it is
//! travels with it as a [`super::Sound`].

use crate::life::signs::calls::{CRIES, Cry, TIMBRES, Voice};

/// Lowest frequency in hertz a call can carry; steps go up from it in sixteenths of an octave.
const BASE_HZ: f32 = 40.0;

/// Pitch steps per octave in a packed call.
const STEPS_PER_OCTAVE: f32 = 16.0;

/// Lowest spacing of the formants in hertz; steps go up from it in eighths of an octave.
const BASE_FORMANT: f32 = 50.0;

/// Formant steps per octave in a packed call.
const FORMANT_STEPS: f32 = 8.0;

/// Lightest caller in kilograms; steps go up from it in halves of an octave.
const BASE_KG: f32 = 0.001;

/// Mass steps per octave in a packed call.
const MASS_STEPS: f32 = 2.0;

/// Strongest push of a cry: a crushing blow.
pub const MOST_FORCE: u8 = 3;

/// One animal call.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Call {
    /// The voice of the species.
    pub voice: Voice,
    /// Why it calls.
    pub cry: Cry,
    /// Who calls in its herd, a byte that shifts its pitch and its pace a little.
    pub one: u8,
    /// Mass of the caller in kilograms: a bigger body is louder, and over a few hundred kilograms
    /// it adds a sub under its voice.
    pub mass: f32,
    /// How hard the cry is pushed, 0 to [`MOST_FORCE`]: 0 for a call of its own accord, then a
    /// light, a heavy and a crushing blow for pain, or a quick and a heavy lunge for an attack.
    pub force: u8,
}

/// Returns `value` as the whole number of `steps` per octave over `base`, at most `top`.
fn octaves(value: f32, base: f32, steps: f32, top: u64) -> u64 {
    ((steps * (value / base).max(1.0).log2()).round() as u64).min(top)
}

impl Call {
    /// Packs the call into 47 bits: pitch 7, timbre 3, notes 2, cry 4, muffled 1, formant 6, print 8,
    /// individual 8, mass 6 and force 2. The pitch is rounded to a sixteenth of an octave, the
    /// formants to an eighth, the mass to half an octave from a gram to about 3000 tonnes.
    pub(super) fn pack(self) -> u64 {
        let v = self.voice;
        let timbre = TIMBRES.iter().position(|t| *t == v.timbre).unwrap_or(0) as u64;
        let cry = CRIES.iter().position(|c| *c == self.cry).unwrap_or(0) as u64;
        octaves(v.hz, BASE_HZ, STEPS_PER_OCTAVE, 127)
            | timbre << 7
            | u64::from(v.notes.clamp(1, 4) - 1) << 10
            | cry << 12
            | u64::from(v.muffled) << 16
            | octaves(v.formant, BASE_FORMANT, FORMANT_STEPS, 63) << 17
            | u64::from(v.print) << 23
            | u64::from(self.one) << 31
            | octaves(self.mass, BASE_KG, MASS_STEPS, 63) << 39
            | u64::from(self.force.min(MOST_FORCE)) << 45
    }

    /// Unpacks a call packed by [`Call::pack`], or nothing when the bits hold none.
    pub(super) fn unpack(bits: u64) -> Option<Self> {
        let field = |shift: u32, width: u32| ((bits >> shift) & ((1 << width) - 1)) as usize;
        let voice = Voice {
            hz: BASE_HZ * (field(0, 7) as f32 / STEPS_PER_OCTAVE).exp2(),
            timbre: *TIMBRES.get(field(7, 3))?,
            notes: field(10, 2) as u8 + 1,
            muffled: field(16, 1) == 1,
            formant: BASE_FORMANT * (field(17, 6) as f32 / FORMANT_STEPS).exp2(),
            print: field(23, 8) as u8,
        };
        Some(Self {
            voice,
            cry: *CRIES.get(field(12, 4))?,
            one: field(31, 8) as u8,
            mass: BASE_KG * (field(39, 6) as f32 / MASS_STEPS).exp2(),
            force: field(45, 2) as u8,
        })
    }
}
