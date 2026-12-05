//! Mining: bare hands in the ground, a crack that grows, the blow that breaks, the debris that
//! settles after it and a piece taken into the pack. What was struck rings as its modes, so a
//! crystal breaks glassy and long, stone short and gritty, ore dense and low, and soil only thuds.

use super::super::kind::Matter;
use super::Layers;
use super::modes::{Mode, contact, grain, life, mode, ring, struck, thump};
use crate::audio::cues::sounds::{deep, noise, tone};
use crate::audio::cues::voice::{Blip, Wave};

/// The chips of a break as they land: the second each one lands, its pitch against the first mode
/// of the matter, and its gain. Each lands later and softer than the one before, within 0.6 s.
const FALLS: [(f32, f32, f32); 5] = [
    (0.09, 2.1, 0.16),
    (0.17, 1.4, 0.13),
    (0.28, 2.6, 0.1),
    (0.41, 1.7, 0.07),
    (0.57, 2.3, 0.05),
];

/// Longest a chip that lands rings, in seconds: it is small.
const CHIP_RING: f32 = 0.06;

/// Bare hands in the ground: the palm pats, the ground crumbles and trickles back, and what was
/// struck answers softly. No tool rings.
pub fn scoop(out: &mut Layers, matter: Matter) {
    out.add(deep(tone(210.0, 120.0, 0.06, 0.0, 0.3)));
    out.add(noise(850.0, 0.16, 0.012, 0.01, 0.22));
    contact(out, matter, 0.22);
    out.add(noise(1800.0, 0.3, 0.06, 0.08, 0.06));
}

/// A crack that grows: in matter that rings, three ticks of the fracture, a short groan that rises
/// and a high mode the crack sets ringing; in soil, a crumble. The stage of the crack sets the size
/// and the level of the strike, so a later stage sounds higher and louder.
pub fn creak(out: &mut Layers, matter: Matter) {
    if !matter.rings() {
        out.add(noise(480.0, 0.2, 0.03, 0.01, 0.16));
        out.add(noise(1300.0, 0.1, 0.01, 0.05, 0.08));
        out.add(deep(tone(95.0, 70.0, 0.16, 0.0, 0.16)));
        return;
    }
    let m = mode(matter);
    for (i, delay) in [0.012, 0.04, 0.075].into_iter().enumerate() {
        let i = i as f32;
        out.add(noise(
            6500.0 - 900.0 * i,
            0.005,
            0.0003,
            delay,
            0.13 - 0.02 * i,
        ));
    }
    out.add(Blip {
        wave: Wave::Soft,
        attack: 0.01,
        ..tone(0.3 * m.hz, 0.36 * m.hz, 0.11, 0.02, 0.08)
    });
    out.add(struck(1.7 * m.hz, life(1.7 * m.hz, m.damp), 0.05, 0.07));
}

/// The blow that breaks: the snap of the fracture, a low thump as heavy as the matter is dense, the
/// lower modes of the piece that comes free, and a burst of grit.
pub fn split(out: &mut Layers, matter: Matter) {
    let (knock, grit) = grain(matter);
    out.add(noise(3200.0, 0.035, 0.0005, 0.0, 0.28));
    out.add(thump(88.0, 44.0, 0.32, 0.004, 0.36 + 0.6 * knock));
    ring(out, matter, (0.72, 0.3));
    out.add(noise(1500.0, 0.26, 0.01, 0.02, 0.06 + 0.4 * grit));
}

/// Returns one chip of a break of matter `m` that lands at `delay` seconds, `ratio` times the first
/// mode high, at `gain`: a short ring of stone, or a soft knock of soil when the matter does not
/// ring.
fn tick(m: Mode, (delay, ratio, gain): (f32, f32, f32), rings: bool) -> Blip {
    match rings {
        true => struck(
            m.hz * ratio,
            life(m.hz * ratio, m.damp).min(CHIP_RING),
            delay,
            gain,
        ),
        false => deep(tone(170.0 * ratio, 100.0 * ratio, 0.05, delay, 1.6 * gain)),
    }
}

/// The debris of a break settling: five chips that land one after the other over 0.6 s, each later
/// and softer, over a trickle of grit.
pub fn debris(out: &mut Layers, matter: Matter) {
    let m = mode(matter);
    for fall in FALLS {
        out.add(tick(m, fall, matter.rings()));
    }
    out.add(noise(2400.0, 0.55, 0.06, 0.05, 0.045));
}

/// A piece taken into the pack: a small tick of it against what the pack holds, and the soft knock
/// of it settling.
pub fn pickup(out: &mut Layers, matter: Matter) {
    let hz = mode(matter).hz;
    out.add(struck(1.3 * hz, 0.035, 0.0, 0.1));
    out.add(noise(3000.0, 0.018, 0.001, 0.0, 0.06));
    out.add(deep(tone(260.0, 180.0, 0.06, 0.035, 0.14)));
}
