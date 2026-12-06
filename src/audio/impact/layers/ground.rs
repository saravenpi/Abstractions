//! The ground: a pick on stone and in soil, a blow refused, wood chopped, and the feet, stomps,
//! runs and spit of big animals. A giant is a sub-bass thump felt more than heard, a softer harmonic
//! over it so small speakers still carry it, and debris that crumbles after it.

use super::super::kind::Matter;
use super::Layers;
use super::modes::{chime, contact, grain, ring, thump};
use crate::audio::cues::sounds::{deep, noise, tone};

/// A pick on stone, ore or crystal that does not break it: the tick of the point, the three first
/// modes of what was struck, grit and a low knock of its mass. Stone throws grit and rings short,
/// crystal rings high and long, a dense ore knocks low and dies fast.
pub fn chip(out: &mut Layers, matter: Matter) {
    let (knock, grit) = grain(matter);
    out.add(noise(4000.0, 0.01, 0.0003, 0.0, 0.26));
    chime(out, matter, (1.0, 0.42));
    out.add(noise(2600.0, 0.09, 0.003, 0.008, grit));
    out.add(deep(tone(170.0, 105.0, 0.07, 0.0, knock)));
}

/// A blow refused: the point ticks, the stone rings high and short, the tool rings back and bounces
/// off once. Nothing breaks, so no grit falls.
pub fn clank(out: &mut Layers, matter: Matter) {
    out.add(noise(4200.0, 0.006, 0.0003, 0.0, 0.24));
    ring(out, matter, (1.2, 0.4));
    ring(out, Matter::Robot, (1.8, 0.2));
    out.add(noise(4200.0, 0.005, 0.0003, 0.075, 0.12));
}

/// A pick in soil: the point meets a grain, the grains crunch, the ground thuds dull and low, and
/// the soil trickles back. Soil does not ring.
pub fn dig(out: &mut Layers, matter: Matter) {
    out.add(noise(3600.0, 0.008, 0.0004, 0.0, 0.14));
    out.add(noise(750.0, 0.11, 0.003, 0.0, 0.3));
    contact(out, matter, 0.45);
    out.add(thump(130.0, 65.0, 0.14, 0.0, 0.3));
    out.add(noise(2100.0, 0.24, 0.04, 0.05, 0.06));
}

/// An axe in wood: a hollow thock, the ring of the trunk, and splinters.
pub fn chop(out: &mut Layers, matter: Matter) {
    out.add(deep(tone(210.0, 150.0, 0.07, 0.0, 0.55)));
    contact(out, matter, 0.5);
    out.add(noise(3000.0, 0.04, 0.001, 0.01, 0.15));
}

/// A footfall of a big animal: the thump, the rumble of the ground, and dirt that crumbles.
pub fn footfall(out: &mut Layers, _matter: Matter) {
    out.add(thump(95.0, 48.0, 0.3, 0.0, 0.8));
    out.add(noise(140.0, 0.5, 0.03, 0.0, 0.22));
    out.add(noise(1200.0, 0.16, 0.01, 0.03, 0.07));
}

/// A stomp: two shocks of the ground a tenth of a second apart, a crack of the crust, and the
/// rumble that rolls out with the ring of dust, slowly.
pub fn quake(out: &mut Layers, _matter: Matter) {
    out.add(thump(75.0, 28.0, 0.9, 0.0, 0.75));
    out.add(noise(900.0, 0.06, 0.002, 0.0, 0.25));
    out.add(deep(tone(58.0, 26.0, 0.8, 0.09, 0.5)));
    out.add(noise(95.0, 1.5, 0.25, 0.1, 0.3));
    out.add(noise(230.0, 1.1, 0.12, 0.18, 0.16));
}

/// A big animal breaking into a run: the first heavy strides over a rising rumble.
pub fn stampede(out: &mut Layers, _matter: Matter) {
    out.add(noise(85.0, 1.5, 0.5, 0.0, 0.3));
    for (i, delay) in [0.0, 0.34, 0.66, 0.96].into_iter().enumerate() {
        out.add(thump(80.0, 42.0, 0.22, delay, 0.65 - 0.08 * i as f32));
    }
}

/// A spit thrown from a mouth: a wet hork, a low push of the throat and the spray leaving the lips.
pub fn spew(out: &mut Layers, _matter: Matter) {
    out.add(noise(600.0, 0.26, 0.03, 0.0, 0.32));
    out.add(deep(tone(140.0, 90.0, 0.16, 0.0, 0.45)));
    out.add(noise(1500.0, 0.16, 0.02, 0.06, 0.14));
}
