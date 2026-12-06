//! The contact of a struck body as modal synthesis: a body that rings sounds as a few decaying
//! sines, its modes, and its matter sets how high they ring and how fast they die.
//!
//! A mode of frequency `f` in a matter of internal friction `tan φ` decays as `exp(-π f tan φ t)`
//! (van den Doel and Pai; Klatzky, Pai and Krotkov): the higher mode dies first, and the damping
//! alone tells wood from metal. A bar rings its second mode 2.756 times over its first (a free
//! Euler-Bernoulli beam), a plate closer, about 1.59 times. Soft matter does not ring: it thuds.

use super::super::kind::Matter;
use super::Layers;
use crate::audio::cues::sounds::{deep, noise, tone};
use crate::audio::cues::voice::{Blip, Wave};

/// Ratio of the second mode to the first in a bar and in a plate.
const RATIOS: (f32, f32) = (2.756, 1.594);

/// Ratio of the third mode to the first in a free bar and in a plate.
const THIRDS: (f32, f32) = (5.404, 2.136);

/// Shortest and longest life of a mode, in seconds.
const LIFE: (f32, f32) = (0.02, 1.2);

/// Time constants a mode is heard for: the envelope of a blip falls as a cube, so three time
/// constants of the decay fit in its length.
const SPANS: f32 = 3.0;

/// How a matter sounds: the first mode in hertz, its internal friction, and true for a bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mode {
    /// First mode of a person-sized piece, in hertz.
    pub hz: f32,
    /// Internal friction `tan φ`: 0.2 for flesh, a thousandth or so for metal.
    pub damp: f32,
    /// True for a bar, whose modes spread wider than those of a plate.
    pub bar: bool,
}

/// Returns how `matter` sounds. The frictions are our estimates, ordered as measured: metal rings
/// longest, then crystal and stone, horn, plate and bone, then wood, and flesh and soil not at all.
/// A dense ore rings lower than stone, as a heavier body of the same size does: a hard ore short, a
/// soft one shorter still, as its grains damp it.
pub fn mode(matter: Matter) -> Mode {
    let (hz, damp, bar) = match matter {
        Matter::Flesh => (160.0, 0.2, false),
        Matter::Hide => (240.0, 0.12, false),
        Matter::Shell => (1500.0, 0.02, false),
        Matter::Plate => (1100.0, 0.012, false),
        Matter::Bone => (950.0, 0.02, true),
        Matter::Horn => (1300.0, 0.01, true),
        Matter::Robot => (1700.0, 0.0015, false),
        Matter::Stone => (2300.0, 0.005, true),
        Matter::Wood => (700.0, 0.025, true),
        Matter::Soil => (110.0, 0.3, false),
        Matter::Crystal => (3400.0, 0.0012, false),
        Matter::SoftOre => (850.0, 0.02, false),
        Matter::HardOre => (1500.0, 0.006, true),
    };
    Mode { hz, damp, bar }
}

/// Returns the seconds a mode of `hz` lasts in matter of friction `damp`.
pub fn life(hz: f32, damp: f32) -> f32 {
    (SPANS / (std::f32::consts::PI * hz * damp.max(1.0e-4))).clamp(LIFE.0, LIFE.1)
}

/// Returns a pure, struck sine of `hz` that lasts `seconds`, starting `delay` seconds late.
pub fn struck(hz: f32, seconds: f32, delay: f32, gain: f32) -> Blip {
    Blip {
        wave: Wave::Sine,
        attack: 0.001,
        ..tone(hz, hz * 0.995, seconds, delay, gain)
    }
}

/// Returns a thump of the ground gliding from `from` to `to` hertz: a sine with a little second
/// harmonic, so that the pitch is heard on speakers that cannot play the fundamental.
pub fn thump(from: f32, to: f32, seconds: f32, delay: f32, gain: f32) -> Blip {
    Blip {
        wave: Wave::Soft,
        attack: 0.01,
        ..tone(from, to, seconds, delay, gain)
    }
}

/// Adds the two first modes of `matter` struck at `gain`, the first `scale` times its own pitch.
pub fn ring(out: &mut Layers, matter: Matter, (scale, gain): (f32, f32)) {
    let m = mode(matter);
    let ratio = if m.bar { RATIOS.0 } else { RATIOS.1 };
    let (one, two) = (m.hz * scale, m.hz * scale * ratio);
    out.add(struck(one, life(one, m.damp), 0.0, gain));
    out.add(struck(two, life(two, m.damp), 0.0, 0.5 * gain));
}

/// Adds the contact with `matter` at `gain`: its modes when it rings, or a thud and, on flesh, a
/// wet noise when it does not.
pub fn contact(out: &mut Layers, matter: Matter, gain: f32) {
    if matter.rings() {
        ring(out, matter, (1.0, gain));
        return;
    }
    let hz = mode(matter).hz;
    out.add(deep(tone(hz, hz * 0.55, 0.12, 0.0, gain)));
    if matter == Matter::Flesh {
        out.add(noise(900.0, 0.09, 0.008, 0.005, 0.35 * gain));
    }
}

/// Adds the three first modes of `matter` struck at `gain`, the first `scale` times its own pitch:
/// the third rings at a third of the gain, and dies first.
pub fn chime(out: &mut Layers, matter: Matter, (scale, gain): (f32, f32)) {
    ring(out, matter, (scale, gain));
    let m = mode(matter);
    let third = m.hz * scale * if m.bar { THIRDS.0 } else { THIRDS.1 };
    out.add(struck(third, life(third, m.damp), 0.0, gain / 3.0));
}

/// Returns how heavy a blow on `matter` sounds under its ring, as the gain of a low knock, and how
/// much grit it throws, as the gain of a noise: a dense ore knocks low, stone throws grit, crystal
/// little of either, soil a dull knock.
pub fn grain(matter: Matter) -> (f32, f32) {
    match matter {
        Matter::SoftOre => (0.3, 0.08),
        Matter::HardOre => (0.26, 0.09),
        Matter::Stone => (0.14, 0.14),
        Matter::Crystal => (0.07, 0.05),
        Matter::Soil => (0.28, 0.1),
        _ => (0.12, 0.06),
    }
}
