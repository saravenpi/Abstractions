//! The near skin of a head: its skull, the lower jaw under it when the jaw is not a part of its
//! own, ears where the kin has them, upper teeth behind the lips of a jaw that opens, and nostrils.

use bevy::math::Vec3;

use super::Look;
use super::coat::Coat;
use super::face::Mask;
use super::fur::grow;
use super::mouth::GUM;
use super::sheet::Skin;
use super::skull::Skull;
use super::snout;
use super::teeth::rows;
use super::tune::{GUM_IN, JAW_FROM, JAW_WIDE};
use crate::life::body::{PartKind, ShapeKind};

/// Returns true when the point `p` of `skull` that faces `normal` is its palate: the underside of
/// the skull in front of the hinge and inside the lower jaw, which shows only when the jaw drops.
/// The edge of the underside, which the closed jaw does not cover, keeps the colour of the face.
fn palate(skull: &Skull, p: Vec3, normal: Vec3) -> bool {
    let t = 0.5 * (p.z / skull.half.z.max(1e-4) + 1.0);
    let within = p.x.abs() < GUM_IN * JAW_WIDE * skull.face.wide(t) * skull.half.x;
    normal.y < -0.6 && t < skull.face.hinge() && t > 2.0 * JAW_FROM && within
}

/// Returns the near skin of the head at part `index` of the species of `look`, in the colours of
/// `coat`. Over a lower jaw that opens it is the skull alone, with its palate and its upper teeth;
/// any other head carries its lower jaw, closed. Every head but a beaked one has nostrils.
pub fn head(look: &Look, index: usize, coat: &Coat) -> Skin {
    let parts = &look.species.body.parts;
    let skull = Skull::of(&parts[index], look.species.role.guild);
    let mask = Mask::of(look, index, coat);
    let jaws = parts
        .iter()
        .filter(|p| p.kind == PartKind::Jaw && p.parent.map(usize::from) == Some(index));
    let jaw = jaws.map(|p| p.shape).next();
    let hinged = jaw == Some(ShapeKind::Taper);
    let (mut skin, tile) = (Skin::default(), coat.tile(look));
    let roof = |p: Vec3, n: Vec3| hinged && palate(&skull, p, n);
    let first = skin.tube(&skull.rings(false), tile);
    if !hinged {
        skin.tube(&skull.rings(true), tile);
    }
    skin.paint(first, |p, n| match roof(p, n) {
        true => GUM,
        false => mask.tone(p, n),
    });
    skin.mark(first, |p, n| roof(p, n) || mask.bare(p));
    snout::ears(&skull, &mask, (&mut skin, tile));
    if coat.furred() {
        grow(&mut skin, look, &parts[index], coat.up);
    }
    if hinged {
        rows(&skull, look, &mut skin, false);
    }
    if jaw != Some(ShapeKind::Spike) {
        snout::nostrils(&skull, look, &mut skin);
    }
    skin
}
