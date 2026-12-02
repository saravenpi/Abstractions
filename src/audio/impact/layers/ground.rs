//! The ground: stone knapped and dug, wood chopped, and the feet, stomps, runs and spit of big
//! animals. A giant is a sub-bass thump felt more than heard, a softer harmonic over it so small
//! speakers still carry it, and debris that crumbles after it.

use super::super::kind::Matter;
use super::Layers;
use super::modes::{contact, ring, struck, thump};
use crate::audio::cues::sounds::{deep, noise, tone};

/// A piece knocked off a rock: the crack of the break, the ring of the stone, two chips that land
/// near and the grit that trickles after.
pub fn chip(out: &mut Layers, matter: Matter) {
    out.add(noise(3500.0, 0.015, 0.0005, 0.0, 0.3));
    contact(out, matter, 0.5);
    out.add(struck(5200.0, 0.02, 0.07, 0.12));
    out.add(noise(1800.0, 0.32, 0.05, 0.06, 0.1));
}

/// A tool too soft for the stone: the stone rings high and short, and the tool bounces off it with
/// a ting of its own. Nothing breaks, so no chips fall.
pub fn clank(out: &mut Layers, matter: Matter) {
    ring(out, matter, (1.2, 0.45));
    ring(out, Matter::Robot, (1.8, 0.2));
}

/// The ground dug: a crunch of grains, a soft thud, and the soil that trickles back.
pub fn dig(out: &mut Layers, matter: Matter) {
    out.add(noise(900.0, 0.12, 0.004, 0.0, 0.3));
    contact(out, matter, 0.5);
    out.add(noise(300.0, 0.2, 0.01, 0.0, 0.2));
    out.add(noise(2000.0, 0.25, 0.05, 0.08, 0.07));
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
