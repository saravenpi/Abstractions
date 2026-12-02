//! Horns: a curved, tapered cone with growth ridges around it, in place of the straight spike drawn
//! from afar. Its tip stays where the tip of the spike is, so its reach is the same.

use bevy::math::{Vec2, Vec3};

use super::Look;
use super::antler;
use super::coat::Coat;
use super::math::{ease, shade};
use super::pipe::{Bow, pipe};
use super::sheet::Skin;
use crate::life::body::{Part, PartKind};

/// Points around a horn.
const SIDES: usize = 10;

/// Returns true when `part` of the species of `look` grows from its head.
pub fn crowns(look: &Look, part: &Part) -> bool {
    let parts = &look.species.body.parts;
    let host = part.parent.and_then(|p| parts.get(usize::from(p)));
    host.is_some_and(|host| host.kind == PartKind::Head)
}

/// Returns the line the horn `part` follows: from its socket to the tip of its plain spike, its tip
/// curving up and back in the frame of the part it grows from. A horn on a head curls by a seeded
/// angle, a spine elsewhere barely.
pub fn bow(look: &Look, part: &Part) -> Bow {
    let lean = part.rest.inverse() * Vec3::new(0.0, 0.8, 0.6);
    let curl = match crowns(look, part) {
        true => 0.5 + 0.9 * look.roll(0x4052),
        false => 0.25,
    };
    Bow {
        from: Vec3::ZERO,
        axis: Vec3::NEG_Y,
        bend: lean.reject_from(Vec3::NEG_Y).normalize_or(Vec3::Z),
        length: part.size.y,
        curl,
    }
}

/// Returns the near skin of the horn at part `index` of the species of `look`: an antler where the
/// rule of the species grows one, else a ridged horn, darker towards its tip.
pub fn grow(look: &Look, index: usize, coat: &Coat) -> Skin {
    let part = &look.species.body.parts[index];
    let bow = bow(look, part);
    if antler::grows(look, part) {
        return antler::antler(look, part, &bow, coat);
    }
    let ridges = match crowns(look, part) {
        true => 3.0 + (4.99 * look.roll(0x21D6)).floor(),
        false => 0.0,
    };
    let radius = 0.25 * (part.size.x + part.size.z);
    let wide = |u: f32| {
        let ridge = 1.0 - 2.0 * ((u * ridges).fract() - 0.5).abs();
        (1.0 - u).max(0.0).powf(0.8) * (1.0 + 0.1 * (1.0 - u) * ridge)
    };
    let steps = 4 * (ridges as usize).max(2);
    let mut rings = pipe(&bow.path(steps), bow.bend, SIDES, |u| {
        Vec2::splat(radius * wide(u))
    });
    rings.insert(0, vec![bow.from; SIDES]);
    let mut skin = Skin::default();
    let first = skin.tube(&rings, look.tile);
    let long = part.size.y.max(1e-3);
    skin.paint(first, |p, n| {
        shade(coat.tone(p, n), 1.0 - 0.4 * ease(-p.y / long))
    });
    skin
}
