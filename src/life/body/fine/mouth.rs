//! Lower jaws and beaks. A jaw is the lower part of the skull of its head, drawn in the frame of the
//! jaw part: as wide and as long as the skull over it, deepest at its angle under the hinge, with
//! the floor of the mouth, a tongue and a row of teeth on each side that the closed mouth hides. A
//! beak is two curved mandibles, hooked by the diet: most for those that tear carrion, least for
//! those that drink nectar.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec2, Vec3};

use super::Look;
use super::coat::{Coat, tissue};
use super::face::Mask;
use super::forms::{plain, round};
use super::math::{ease, shade};
use super::pipe::{Bow, pipe};
use super::sheet::Skin;
use super::skull::Skull;
use super::teeth::rows;
use super::tune::{GUM_IN, JAW_WIDE};
use crate::life::Guild;
use crate::life::body::{Part, PartKind};

/// Linear RGB colour of the gums, the palate and the floor of a mouth.
pub(super) const GUM: [f32; 3] = [0.2, 0.09, 0.08];

/// Linear RGB colour of a tongue.
const TONGUE: [f32; 3] = [0.4, 0.19, 0.19];

/// Half width of a tongue over the half width of the jaw, its half length over the length of the
/// mouth, and its half thickness over the overlap of the jaws.
const LOBE: [f32; 3] = [0.45, 0.3, 0.6];

/// Returns the near skin of the lower jaw at part `index` of the species of `look`: the lower part
/// of the skull of its head in the colours of that head, with the floor of the mouth on top, a
/// tongue and its teeth, laid in the frame of the jaw. A jaw that hangs on no head is drawn plain,
/// in the colours of `coat`.
pub fn jaw(look: &Look, index: usize, coat: &Coat) -> Skin {
    let parts = &look.species.body.parts;
    let part = &parts[index];
    let host = part.parent.map(usize::from);
    let head = host.filter(|&h| parts[h].kind == PartKind::Head);
    let Some((head, hide)) = head.and_then(|h| Some((h, tissue(look.species, &parts[h])?))) else {
        return plain(look, part, coat);
    };
    let skull = Skull::of(&parts[head], look.species.role.guild);
    let mask = Mask::of(look, head, &Coat::of(look, head, hide));
    let mut built = Skin::default();
    let first = built.tube(&skull.rings(true), look.tile);
    let floor = |p: Vec3, n: Vec3| {
        let t = 0.5 * (p.z / skull.half.z.max(1e-4) + 1.0);
        let within = p.x.abs() < GUM_IN * JAW_WIDE * skull.face.wide(t) * skull.half.x;
        n.y > 0.6 && p.y > skull.face.lips(t) * skull.half.y && within
    };
    built.paint(first, |p, n| match floor(p, n) {
        true => GUM,
        false => mask.tone(p, n),
    });
    built.mark(first, |p, n| floor(p, n) || mask.bare(p));
    tongue(&skull, look, &mut built);
    rows(&skull, look, &mut built, true);
    let back = part.rest.inverse();
    let mut skin = Skin::default();
    skin.join(&built, (back * -part.socket, back));
    skin
}

/// Adds the tongue of the lower jaw of `skull` to `skin`, in the frame of the head: a flat lobe on
/// the floor of the mouth, under the palate while the mouth is closed.
fn tongue(skull: &Skull, look: &Look, skin: &mut Skin) {
    let (face, half) = (skull.face, skull.half);
    let t = 0.5 * face.hinge();
    let [floor, roof] = skull.bite(t);
    let size = Vec3::new(
        LOBE[0] * face.wide(t) * half.x,
        LOBE[1] * face.hinge() * 2.0 * half.z,
        LOBE[2] * 0.5 * (roof - floor) * half.y,
    );
    let mut lobe = Skin::default();
    let first = lobe.tube(&round(size, 10, 2.0), look.tile);
    lobe.paint(first, |_, _| TONGUE);
    lobe.mark(first, |_, _| true);
    let at = Vec3::new(0.0, roof * half.y, (2.0 * t - 1.0) * half.z);
    skin.join(&lobe, (at, Quat::from_rotation_x(FRAC_PI_2)));
}

/// Adds one mandible of a beak to `skin`: a cone along `bow`, `size` wide and deep at its root, in the
/// colours of `coat`, darker towards the tip of a beak `long` metres long.
fn mandible(skin: &mut Skin, (bow, size): (Bow, Vec2), (look, coat): (&Look, &Coat), long: f32) {
    let wide = |u: f32| size * (1.0 - u).max(0.0).powf(0.6);
    let mut rings = pipe(&bow.path(8), Vec3::X, 12, wide);
    rings.insert(0, vec![bow.from; 12]);
    let first = skin.tube(&rings, look.tile);
    skin.paint(first, |p, n| {
        shade(coat.tone(p, n), 1.0 - 0.35 * ease(-p.y / long.max(1e-3)))
    });
}

/// Returns the near skin of the beak `part`: an upper mandible that arches and hooks down over a
/// shorter lower one, hooked by the diet.
pub fn beak(look: &Look, part: &Part, coat: &Coat) -> Skin {
    let (wide, long, deep) = (0.5 * part.size.x, part.size.y, 0.5 * part.size.z);
    let hook = match look.species.role.guild {
        Guild::Scavenger => 0.75,
        Guild::Frugivore => 0.5,
        Guild::Nectar => 0.08,
        _ => 0.3,
    };
    let bow = |from: f32, bend: Vec3, (length, curl): (f32, f32)| Bow {
        from: Vec3::Z * from * deep,
        axis: Vec3::NEG_Y,
        bend,
        length,
        curl,
    };
    let upper = (
        bow(-0.25, Vec3::Z, (long, hook)),
        Vec2::new(wide, 0.62 * deep),
    );
    let under = bow(0.4, Vec3::NEG_Z, (0.8 * long, 0.4 * hook + 0.05));
    let mut skin = Skin::default();
    mandible(&mut skin, upper, (look, coat), long);
    mandible(
        &mut skin,
        (under, Vec2::new(0.85 * wide, 0.36 * deep)),
        (look, coat),
        long,
    );
    skin
}
