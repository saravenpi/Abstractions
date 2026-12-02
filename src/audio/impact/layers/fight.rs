//! The rest of a fight: a big limb thrown, a dodge, a parry, a blow on a guard, a broken guard and
//! a killing blow.

use super::super::kind::Matter;
use super::Layers;
use super::modes::{contact, ring, struck};
use crate::audio::cues::sounds::{deep, noise, tone};

/// A big limb or body thrown at a foe: the air it pushes, swelling in and falling off, low for the
/// whole body and higher for the limb. The size of the animal lowers and lengthens it.
pub fn lunge(out: &mut Layers, _matter: Matter) {
    out.add(noise(320.0, 0.4, 0.14, 0.0, 0.45));
    out.add(noise(950.0, 0.25, 0.09, 0.03, 0.2));
}

/// A dodge: a quick swish of the body through the air, the whine of the servos, and the feet
/// scuffing the ground as they push off.
pub fn dodge(out: &mut Layers, _matter: Matter) {
    out.add(noise(1600.0, 0.2, 0.05, 0.0, 0.3));
    out.add(tone(900.0, 1300.0, 0.14, 0.0, 0.05));
    out.add(noise(420.0, 0.09, 0.004, 0.12, 0.22));
}

/// A parry: a bright clang of two hard edges, its modes ringing long, and the hiss of one edge
/// sliding off the other.
pub fn parry(out: &mut Layers, _matter: Matter) {
    out.add(noise(5000.0, 0.02, 0.0005, 0.0, 0.25));
    ring(out, Matter::Robot, (1.25, 0.45));
    out.add(struck(2125.0 * 2.14, 0.4, 0.0, 0.15));
    out.add(noise(6000.0, 0.28, 0.01, 0.01, 0.08));
}

/// A blow taken on a guard: a dull clank of the guard, and the thud of the arm taking it.
pub fn guard(out: &mut Layers, matter: Matter) {
    out.add(deep(tone(160.0, 90.0, 0.12, 0.0, 0.6)));
    contact(out, matter, 0.4);
    out.add(noise(900.0, 0.04, 0.001, 0.0, 0.15));
}

/// A guard or a poise broken: a sharp crack and a falling jolt.
pub fn stagger(out: &mut Layers, _matter: Matter) {
    out.add(noise(1800.0, 0.035, 0.0008, 0.0, 0.3));
    out.add(deep(tone(300.0, 110.0, 0.1, 0.0, 0.5)));
}

/// A killing blow: a crunch, a low thud, and the body giving way after it. A bigger body falls
/// lower and longer.
pub fn kill(out: &mut Layers, matter: Matter) {
    out.add(noise(700.0, 0.08, 0.002, 0.0, 0.25));
    out.add(deep(tone(90.0, 38.0, 0.5, 0.0, 0.7)));
    out.add(noise(240.0, 0.45, 0.03, 0.12, 0.25));
    contact(out, matter, 0.3);
}
