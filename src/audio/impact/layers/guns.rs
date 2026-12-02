//! What a gun adds to its shot and its reload. The close shot itself, its boom, crack and barrel
//! ring, stays the one of [`crate::audio::hit`]: these are the far report that rolls on after it, the
//! casing that falls, and the mechanism in the hands.

use super::super::kind::Matter;
use super::Layers;
use super::modes::struck;
use crate::audio::cues::sounds::{deep, noise, tone};

/// The far report of a gunshot: a low roll that swells and dies slowly, a higher one under it, and
/// the slap of the shot off the ground and the hills a quarter second later. Far off, the air takes
/// the crack of the close shot and this is what is left.
pub fn report(out: &mut Layers, _matter: Matter) {
    out.add(noise(380.0, 1.1, 0.03, 0.02, 0.3));
    out.add(noise(140.0, 1.5, 0.12, 0.06, 0.25));
    out.add(noise(900.0, 0.09, 0.004, 0.24, 0.12));
    out.add(noise(600.0, 0.12, 0.006, 0.52, 0.06));
}

/// A spent casing: thrown out as the bolt is worked, it rings three times as it bounces.
pub fn casing(out: &mut Layers, _matter: Matter) {
    out.add(struck(4300.0, 0.05, 0.45, 0.2));
    out.add(struck(5600.0, 0.04, 0.58, 0.14));
    out.add(struck(3900.0, 0.03, 0.66, 0.1));
}

/// The bolt of a rifle worked: a clack open, a clack shut.
pub fn bolt(out: &mut Layers, _matter: Matter) {
    out.add(noise(2200.0, 0.025, 0.0008, 0.0, 0.25));
    out.add(tone(700.0, 520.0, 0.035, 0.0, 0.18));
    out.add(noise(2600.0, 0.025, 0.0008, 0.18, 0.28));
    out.add(tone(900.0, 640.0, 0.035, 0.18, 0.2));
}

/// A ramrod down a barrel: a long scrape of metal on metal, and two taps as it seats the ball.
pub fn ramrod(out: &mut Layers, _matter: Matter) {
    out.add(noise(1400.0, 0.38, 0.1, 0.0, 0.14));
    out.add(struck(620.0, 0.04, 0.42, 0.25));
    out.add(struck(660.0, 0.04, 0.58, 0.22));
}

/// A round seated in its place: a click and the knock of the metal.
pub fn load(out: &mut Layers, _matter: Matter) {
    out.add(noise(3000.0, 0.015, 0.0005, 0.0, 0.22));
    out.add(deep(tone(1500.0, 1300.0, 0.025, 0.0, 0.12)));
}
