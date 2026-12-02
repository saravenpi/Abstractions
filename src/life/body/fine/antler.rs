//! Antlers, grown by a rule: a curved beam carries a seeded number of tines on the inside of its
//! curve, each shorter than the one before, and on a large antler the last tine forks once more.

use bevy::math::{Vec2, Vec3};

use super::Look;
use super::coat::Coat;
use super::horn::crowns;
use super::pipe::{Bow, pipe};
use super::sheet::Skin;
use crate::life::Guild;
use crate::life::body::Part;

/// Points around a beam or a tine.
const SIDES: usize = 8;

/// Share of the species that could carry antlers that do.
const ODDS: f32 = 0.6;

/// Returns true when the horn `part` of the species of `look` is an antler: one of a pair on the head
/// of a plant eater, for a seeded share of those species.
pub fn grows(look: &Look, part: &Part) -> bool {
    let guild = look.species.role.guild;
    let eats = matches!(guild, Guild::Browser | Guild::Grazer | Guild::Frugivore);
    eats && part.side != 0 && crowns(look, part) && look.roll(0xA71E) < ODDS
}

/// Returns the near skin of the antler `part` whose beam follows `beam`, painted with `coat`.
pub fn antler(look: &Look, part: &Part, beam: &Bow, coat: &Coat) -> Skin {
    let mut skin = Skin::default();
    let radius = 0.2 * (part.size.x + part.size.z);
    let tines = 2 + (3.99 * look.roll(0x714E)) as usize;
    branch(&mut skin, (beam, radius), look, tines);
    skin.paint(0, |p, n| coat.tone(p, n));
    skin
}

/// Adds a branch along `bow`, `radius` thick at its root, and the `tines` its rule gives it: evenly
/// along it from near its root, on the inside of its curve, leaning towards its tip. The last tine of
/// four or more carries one tine of its own.
fn branch(skin: &mut Skin, (bow, radius): (&Bow, f32), look: &Look, tines: usize) {
    let steps = if tines > 0 { 8 } else { 5 };
    let wide = |u: f32| Vec2::splat(radius * (1.0 - u).max(0.0).powf(0.45));
    let mut rings = pipe(&bow.path(steps), bow.bend, SIDES, wide);
    rings.insert(0, vec![bow.from; SIDES]);
    skin.tube(&rings, look.tile);
    let flat = bow.axis.cross(bow.bend);
    for k in 0..tines {
        let u = 0.18 + 0.7 * k as f32 / tines as f32;
        let along = (bow.at(u + 0.05) - bow.at(u - 0.05)).normalize_or(bow.axis);
        let axis = (flat.cross(along) * 0.8 + along * 0.6).normalize_or(bow.bend);
        let vary = 0.85 + 0.3 * look.roll(0x71E5 + k as u64);
        let tine = Bow {
            from: bow.at(u),
            axis,
            bend: along.reject_from(axis).normalize_or(bow.axis),
            length: (0.42 - 0.06 * k as f32).max(0.15) * bow.length * vary,
            curl: 0.5,
        };
        let root = 0.7 * radius * (1.0 - u).powf(0.45);
        let forks = usize::from(tines >= 4 && k + 1 == tines);
        branch(skin, (&tine, root), look, forks);
    }
}
