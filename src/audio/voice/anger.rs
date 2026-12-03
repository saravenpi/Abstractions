//! The calm voice and the angry voice of a species, and what size gives the angry one.
//!
//! An animal does not always roar: it growls or rumbles at rest and roars when angry (Hosoi on the
//! voices of Monster Hunter Wilds, ESA 2025). A threat, a chase and an attack use the angry voice:
//! the grit of a growl, pulses of noise as the folds open, and over a big body a scream two and a
//! half to four times higher, the layers of a film roar (Rydstrom on the T. rex, NPR 2013). A predator
//! lowers its larynx and swells its sub when it threatens, to sound bigger than it is (Fitch and Reby
//! 2001, Proc R Soc B 268, 1669-1675). Small animals get neither grit nor scream: they stay soft.

use super::tune::{
    ANGRY_SUB, GRIT, GRIT_KG, REF_KG, SCREAM, SCREAM_KG, SCREAM_RATIO, SCREAM_RING,
    SCREAM_RING_SPAN, SUB, SUB_KG, SUB_KG_PREDATOR,
};
use crate::audio::call::Call;
use crate::life::signs::calls::{Cry, Timbre};
use crate::render::smoothstep;

/// Returns true when `cry` uses the angry voice: a threat, a chase or an attack.
pub fn angry(cry: Cry) -> bool {
    matches!(cry, Cry::Threat | Cry::Chase | Cry::Attack)
}

/// Returns true when a voice of `timbre` belongs to a predator: hunters growl, ambushers hiss.
pub fn predator(timbre: Timbre) -> bool {
    matches!(timbre, Timbre::Growl | Timbre::Hiss)
}

/// Returns the level of the sub under the larynx of `call`: from a few hundred kilograms for most
/// animals, from about a hundred for a predator, and stronger when a predator is angry.
pub fn sub(call: &Call) -> f32 {
    let hunts = predator(call.voice.timbre);
    let kg = if hunts { SUB_KG_PREDATOR } else { SUB_KG };
    let level = SUB * smoothstep(kg.0, kg.1, call.mass);
    match hunts && angry(call.cry) {
        true => (ANGRY_SUB * level).min(SUB),
        false => level,
    }
}

/// Returns the level of the grit in `call`: none in the calm call of a prey animal, a rumble in the
/// calm call of a predator, more in fear and pain, most in anger; none for a small body.
pub fn grit(call: &Call) -> f32 {
    let cry = match call.cry {
        c if angry(c) => GRIT.0,
        Cry::Alarm | Cry::Distress | Cry::Pain | Cry::Death => GRIT.1,
        _ if predator(call.voice.timbre) => GRIT.2,
        _ => 0.0,
    };
    cry * smoothstep(GRIT_KG.0, GRIT_KG.1, call.mass)
}

/// Returns the level of the scream over `call`: in anger and in pain, only over a big body.
pub fn scream(call: &Call) -> f32 {
    let cry = match call.cry {
        c if angry(c) => SCREAM.0,
        Cry::Pain | Cry::Death => SCREAM.1,
        _ => 0.0,
    };
    cry * smoothstep(SCREAM_KG.0, SCREAM_KG.1, call.mass)
}

/// Returns the ratio of the pitch of the scream over the body for the voice `print`.
pub fn ratio(print: u8) -> f32 {
    let pick = f32::from(print >> 5) / 7.0;
    SCREAM_RATIO.0 + (SCREAM_RATIO.1 - SCREAM_RATIO.0) * pick
}

/// Returns the hertz of the resonance the scream of an animal of `mass` kilograms rings.
pub fn ring(mass: f32) -> f32 {
    let hz = SCREAM_RING.0 * (mass.max(1e-3) / REF_KG).powf(SCREAM_RING.1);
    hz.clamp(SCREAM_RING_SPAN.0, SCREAM_RING_SPAN.1)
}
