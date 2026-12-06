//! The robot of this machine hurt, heard from inside its shell: a short clank of the struck plate
//! with its two inharmonic partials, a thunk through the frame, then a servo that stutters twice
//! as it catches the blow. A hard blow is muffled: the bright tick and partials give way to a
//! heavy thud, a dull clank and a longer stutter of three.

use super::super::kind::Matter;
use super::Layers;
use super::modes::struck;
use crate::audio::cues::sounds::{deep, noise, tone};

/// Seconds after the blow at which each catch of the servo starts, for a blow and a hard blow.
const CATCH: ([f32; 2], [f32; 3]) = ([0.07, 0.115], [0.11, 0.17, 0.24]);

/// The robot hurt: the tick and the clank of the plate, the thunk of the frame, two catches of the
/// servo.
pub fn hurt(out: &mut Layers, _matter: Matter) {
    out.add(noise(3200.0, 0.018, 0.0005, 0.0, 0.22));
    out.add(struck(410.0, 0.16, 0.0, 0.35));
    out.add(struck(410.0 * 2.76, 0.08, 0.0, 0.18));
    out.add(deep(tone(150.0, 95.0, 0.09, 0.0, 0.45)));
    out.add(tone(230.0, 180.0, 0.028, CATCH.0[0], 0.16));
    out.add(tone(210.0, 160.0, 0.028, CATCH.0[1], 0.11));
}

/// The robot hurt hard, muffled: a heavy thud, a dull clank, a low crunch, three catches of the
/// servo, each lower.
pub fn wrecked(out: &mut Layers, _matter: Matter) {
    out.add(deep(tone(110.0, 55.0, 0.3, 0.0, 0.7)));
    out.add(struck(290.0, 0.22, 0.0, 0.25));
    out.add(noise(600.0, 0.12, 0.002, 0.0, 0.25));
    out.add(tone(190.0, 140.0, 0.035, CATCH.1[0], 0.18));
    out.add(tone(170.0, 120.0, 0.035, CATCH.1[1], 0.13));
    out.add(tone(150.0, 95.0, 0.05, CATCH.1[2], 0.1));
}
