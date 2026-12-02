//! Blows that land, one recipe per kind of blow: the transient of the blow first, then the contact
//! with what it struck, then what follows. The same blow sounds wet on flesh and rings on a plate.

use super::super::kind::Matter;
use super::Layers;
use super::modes::{contact, struck};
use crate::audio::cues::sounds::{deep, noise, tone};

/// An edge drawn through: a short bright hiss of the edge, the contact, and on hard matter the edge
/// scraping along it.
pub fn slash(out: &mut Layers, matter: Matter) {
    out.add(noise(3400.0, 0.06, 0.002, 0.0, 0.3));
    contact(out, matter, 0.7);
    if matter.rings() {
        out.add(noise(2600.0, 0.14, 0.01, 0.01, 0.12));
    }
}

/// A point driven in: a narrow tick, a short push of noise, and the contact under them.
pub fn pierce(out: &mut Layers, matter: Matter) {
    out.add(struck(2400.0, 0.02, 0.0, 0.35));
    out.add(noise(1800.0, 0.05, 0.002, 0.0, 0.2));
    contact(out, matter, 0.6);
}

/// A blunt blow: a deep thud that carries the weight, and the contact over it.
pub fn blunt(out: &mut Layers, matter: Matter) {
    out.add(deep(tone(120.0, 58.0, 0.18, 0.0, 0.6)));
    contact(out, matter, 0.45);
    out.add(noise(700.0, 0.05, 0.002, 0.0, 0.15));
}

/// A bullet that lands: a sharp crack, a whip falling in pitch, and the contact.
pub fn bullet(out: &mut Layers, matter: Matter) {
    out.add(noise(4000.0, 0.012, 0.0005, 0.0, 0.3));
    out.add(tone(1800.0, 600.0, 0.04, 0.0, 0.12));
    contact(out, matter, 0.6);
}

/// A blast: a crack, a boom that falls, debris that rains, and the rumble after.
pub fn blast(out: &mut Layers, matter: Matter) {
    out.add(noise(1500.0, 0.03, 0.001, 0.0, 0.3));
    out.add(deep(tone(72.0, 30.0, 0.7, 0.0, 0.7)));
    out.add(noise(220.0, 0.8, 0.01, 0.02, 0.25));
    out.add(noise(1300.0, 0.5, 0.05, 0.08, 0.08));
    contact(out, matter, 0.3);
}

/// Jaws that close: a crunch, the contact, and a second crunch as they set.
pub fn bite(out: &mut Layers, matter: Matter) {
    out.add(noise(1200.0, 0.05, 0.002, 0.0, 0.3));
    contact(out, matter, 0.6);
    out.add(noise(800.0, 0.06, 0.002, 0.045, 0.25));
}

/// Claws that rake: three scrapes, one per claw, and the contact under the first.
pub fn claw(out: &mut Layers, matter: Matter) {
    out.add(noise(2600.0, 0.035, 0.002, 0.0, 0.22));
    contact(out, matter, 0.5);
    out.add(noise(2900.0, 0.035, 0.002, 0.028, 0.2));
    out.add(noise(2400.0, 0.035, 0.002, 0.055, 0.18));
}

/// A glob of spit that lands: a wet slap, a low smack and the contact, which spit deadens.
pub fn splat(out: &mut Layers, matter: Matter) {
    out.add(noise(520.0, 0.22, 0.004, 0.0, 0.3));
    out.add(deep(tone(130.0, 62.0, 0.14, 0.0, 0.6)));
    contact(out, matter, 0.3);
}
