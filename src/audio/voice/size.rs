//! What the size of a body and the strain of a cry add to a call, worked out once when it starts:
//! how loud it is beside the animal, the sub under a big one, the grit and the scream of an angry
//! one, the buzz of a scream and the screech of a whistle in pain.

use super::anger::{grit, ratio, ring, scream, sub};
use super::tune::{
    BUZZ_FORCE, BUZZ_HZ, BUZZ_KG, FAR_KG, LOUD, REF_KG, SCREAM_RATIO, SCREAM_RING, SCREECH, STRAIN,
};
use crate::audio::call::{Call, MOST_FORCE};
use crate::life::signs::calls::Cry;
use crate::render::smoothstep;

/// What size and strain add to one call.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Heft {
    /// Gain against a call of an animal of [`REF_KG`] pushed by nothing.
    pub gain: f32,
    /// Roughness added to every note, 0 to 1.
    pub rough: f32,
    /// Factor of the length of every note.
    pub stretch: f32,
    /// Level of the sub against the body of the voice, 0 for none.
    pub sub: f32,
    /// Depth of the buzz, 0 to 1, and its rate in hertz.
    pub buzz: (f32, f32),
    /// Index in radians of the screech of a whistle at full roughness, 0 for none.
    pub screech: f32,
    /// Level of the grit of a growl against the folds, 0 for none.
    pub grit: f32,
    /// Level of the scream over the body, 0 for none.
    pub scream: f32,
    /// Ratio of the pitch of the scream over that of the body.
    pub ratio: f32,
    /// Hertz of the resonance the scream rings.
    pub ring: f32,
}

impl Heft {
    /// Nothing added: what an idle voice holds.
    pub const NONE: Heft = Heft {
        gain: 1.0,
        rough: 0.0,
        stretch: 1.0,
        sub: 0.0,
        buzz: (0.0, BUZZ_HZ.1),
        screech: 0.0,
        grit: 0.0,
        scream: 0.0,
        ratio: SCREAM_RATIO.0,
        ring: SCREAM_RING.0,
    };
}

/// Returns the gain beside it of an animal of `mass` kilograms against one of [`REF_KG`].
pub fn loud(mass: f32) -> f32 {
    (mass.max(1e-4) / REF_KG).powf(LOUD.0).clamp(LOUD.1, LOUD.2)
}

/// Returns the depth of the buzz of `cry` pushed by `force`: none in a calm call, a rattle in a
/// growl, deep in pain and in a death cry.
pub fn depth(cry: Cry, force: u8) -> f32 {
    let calm = match cry {
        Cry::Contact | Cry::Young => return 0.0,
        Cry::Threat | Cry::Chase => 0.15,
        Cry::Alarm => 0.2,
        Cry::Distress | Cry::Attack | Cry::Pain => 0.3,
        Cry::Death => 0.35,
    };
    (calm + BUZZ_FORCE.0 * f32::from(force)).min(BUZZ_FORCE.1)
}

/// Returns the rate in hertz of the buzz of an animal of `mass` kilograms: fast for a small one,
/// slow for a giant.
fn rate(mass: f32) -> f32 {
    let big = smoothstep(BUZZ_KG.0, BUZZ_KG.1, mass.max(1e-4).log10());
    BUZZ_HZ.1 + (BUZZ_HZ.0 - BUZZ_HZ.1) * big
}

/// Returns what size and strain add to `call`, voiced through a larynx when `larynx` and through a
/// syrinx when `syrinx`: the sub, the grit and the scream need folds to drive them, the screech a
/// pure tone to bend.
pub fn heft(call: &Call, (larynx, syrinx): (bool, bool)) -> Heft {
    let (rough, gain, stretch) = STRAIN[usize::from(call.force.min(MOST_FORCE))];
    let folds = |level: f32| if larynx { level } else { 0.0 };
    Heft {
        gain: loud(call.mass) * gain,
        rough,
        stretch,
        sub: folds(sub(call)),
        buzz: (depth(call.cry, call.force), rate(call.mass)),
        screech: if syrinx { SCREECH.0 } else { 0.0 },
        grit: folds(grit(call)),
        scream: folds(scream(call)),
        ratio: ratio(call.voice.print),
        ring: ring(call.mass),
    }
}

/// Returns how many times farther than the earshot of the hearing an animal of `mass` kilograms is
/// heard: once up to [`FAR_KG`], then as the cube root of its mass over it.
pub fn far(mass: f32) -> f32 {
    (mass.max(0.0) / FAR_KG).cbrt().max(1.0)
}
