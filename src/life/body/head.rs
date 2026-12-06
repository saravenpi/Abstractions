//! Heads shaped by the donor animals of the archetype, the diet and the size of the species: a cranium
//! and a muzzle on one skull (`face`), eyes at the junction of the two, and at the mouth a lower jaw
//! for hunters, horns for most grazers, a beak for seed and fruit eaters, a sieve for filter feeders, a gland for
//! decomposers. Eyes grow where light is dim and shrink against the head on large animals, within the
//! span that keeps them readable.

mod face;
mod kin;
mod mouth;
mod profile;
mod relief;
mod shape;
mod tune;

pub use self::face::Face;
pub use self::kin::Kin;
pub use self::mouth::{beaked, jawed};
pub use self::shape::Nose;

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use self::mouth::{beak, frill, gland, jaw, sieve};
use self::tune::{
    BOXY, BROW_AT, EYE_RANGE, EYE_SHRINK, EYE_SPAN, EYE_WIDE, FACE_SIZE, HORNED, NUB,
};
use super::fine::math::lerp;
use super::fine::skull::Skull;
use super::frame::{aim, frame};
use super::make::Make;
use super::piece::piece;
use super::{FeatureKind, PartKind, ShapeKind};
use crate::life::Guild;

/// The horn sets: width over the head width, length over the plain one, root and direction in the
/// frame of the head, whose muzzle points to -Z. A root is a share along the skull and a turn around
/// it from the right side, a quarter turn being the top: the nasal horn grows on the bridge of the
/// snout, that share of the way from the nose to the eye, and every other horn on the cranium, that
/// share of the way from the brow ridge to the back of the skull, and points up, out or back. Only
/// the nasal horn leans within 65 degrees of the front, yet most horns rise steeply and lean a little
/// forward, so they stand clear of the neck and the shoulders seen from the side. Swept horns, a
/// rising crest, a nasal horn, lyre horns, bull horns and a crown spire.
const STYLES: [(f32, f32, [f32; 2], [f32; 3]); 6] = [
    (0.22, 1.0, [0.2, 1.0], [0.75, 0.8, -0.3]),
    (0.22, 1.0, [0.3, 1.15], [0.35, 0.85, 0.75]),
    (0.26, 1.15, [0.45, FRAC_PI_2], [0.0, 0.95, -0.55]),
    (0.22, 1.0, [0.25, 1.0], [0.4, 0.9, -0.1]),
    (0.24, 1.2, [0.2, 0.85], [0.85, 0.55, -0.45]),
    (0.20, 1.35, [0.3, FRAC_PI_2], [0.0, 0.90, 0.45]),
];

/// The style of the nasal horn, the only one that leans forward: a rhino carries it.
const NOSE: usize = 2;

/// The style a head that is no rhino's carries where its dice draw a nasal horn: a crown spire.
const SPIRE: usize = 5;

/// Adds a head of plain length `length` under `parent` at `socket`, hanging from level in the body
/// frame as its kin carries it, with its eyes and mouth parts. Returns the index of the head.
pub fn head(m: &mut Make, parent: u8, socket: Vec3, length: f32) -> u8 {
    let drawn = Face::draw(m, length);
    let carry = Quat::from_rotation_x(-m.kin.shape().carry);
    hang(m, parent, (socket, carry), drawn)
}

/// Adds the head of extent `size` and face number `code` (`Face::draw`) under `parent` at
/// `socket`, turned `pose` in the body frame, with its eyes and mouth parts. Returns the index of
/// the head.
pub fn hang(
    m: &mut Make,
    parent: u8,
    (socket, pose): (Vec3, Quat),
    (size, code): (Vec3, f32),
) -> u8 {
    let (_, turn) = frame(&m.kit.body.parts, usize::from(parent));
    let solid = match m.kin.shape().power >= BOXY {
        true => ShapeKind::Block,
        false => ShapeKind::Ball,
    };
    let part = piece(PartKind::Head, solid, size)
        .at(socket)
        .turned(turn.inverse() * pose)
        .of(0, code);
    let index = m.kit.add(Some(parent), part);
    let skull = Skull::of(&m.kit.body.parts[usize::from(index)], m.guild);
    eyes(m, index, &skull);
    mouth(m, index, &skull);
    index
}

/// Adds a pair of eyes on the head `head` whose skull is `skull`, if they fit, where the cranium
/// meets the face: in front and close to look forward on a hunter, further back and on the sides of
/// a plant eater that watches all around. A larger animal has smaller eyes against its head, but
/// never so small that they cannot be seen from afar.
fn eyes(m: &mut Make, head: u8, skull: &Skull) {
    if !m.kit.fits(2) {
        return;
    }
    let size = 2.0 * skull.half;
    let shrink = (m.t.size / FACE_SIZE).powf(-EYE_SHRINK);
    let plain = m.t.eye * shrink.clamp(EYE_RANGE.0, EYE_RANGE.1);
    let share = plain.clamp(EYE_SPAN.0, EYE_SPAN.1);
    let radius = (share * size.y).min(EYE_WIDE * size.x);
    let (along, turn) = match m.guild {
        Guild::Hunter | Guild::Ambusher => (-0.02, 0.62),
        Guild::Grazer | Guild::Browser => (0.06, 0.5),
        _ => (0.02, 0.56),
    };
    let socket = skull.at(skull.face.muzzle + along, turn);
    let eye = piece(PartKind::Eye, ShapeKind::Ball, Vec3::splat(2.0 * radius)).at(socket);
    m.kit.pair([head; 2], eye.of(2, 1.0));
}

/// Adds what the guild puts on the head `head` whose skull is `skull`: horns, ear frills where the
/// kin has no ear, a lower jaw, a beak, a sieve or a gland. Horns are what a plant eater is told by:
/// most grazers carry a full set, and a hunter is told by its jaw and carries small horns at most.
fn mouth(m: &mut Make, head: u8, skull: &Skull) {
    let (size, eared) = (2.0 * skull.half, skull.face.shape.ear > 0.0);
    let bare = !eared && m.kit.fits(2);
    let horned = match m.guild {
        Guild::Grazer => m.chance(HORNED.0),
        Guild::Browser => !bare && m.chance(HORNED.1),
        Guild::Hunter | Guild::Ambusher => m.chance(HORNED.2),
        _ => false,
    };
    match m.guild {
        Guild::Grazer if horned => horns(m, head, size, 1.1),
        Guild::Grazer | Guild::Browser if bare => frill(m, head, size),
        Guild::Browser if horned => horns(m, head, size, 0.95),
        Guild::Hunter | Guild::Ambusher => {
            jaw(m, head, skull);
            if horned {
                horns(m, head, size, NUB);
            }
        }
        Guild::Filter => sieve(m, head, size),
        Guild::Nectar => beak(m, head, skull, 1.1),
        Guild::Frugivore | Guild::Granivore | Guild::Scavenger => beak(m, head, skull, 0.5),
        Guild::Decomposer | Guild::Parasite => gland(m, head, size),
        _ => {}
    }
}

/// Returns the share along the head of face `face` at which a horn of style `style` roots, `along`
/// of the way from the nose to the eye for the nasal horn, else from the brow ridge to the back of
/// the skull, above and behind the eyes.
fn root(face: &Face, style: usize, along: f32) -> f32 {
    match style {
        NOSE => along * face.muzzle,
        _ => lerp(face.muzzle + BROW_AT, 1.0, along),
    }
}

/// Adds horns, swept crests, bull horns, lyre horns, a crown spire or, on a rhino, a nasal horn
/// on `head`, sized for a head of extent `size` and rooted on its skull.
pub fn horns(m: &mut Make, head: u8, size: Vec3, scale: f32) {
    let drawn = m.rng.below(6) as usize;
    let style = match drawn == NOSE && m.kin != Kin::Rhino {
        true => SPIRE,
        false => drawn,
    };
    let (w, long, [along, turn], dir) = STYLES[style];
    let single = turn == FRAC_PI_2;
    let length = scale * size.y * m.t.append * m.vary(0.2) * long;
    if !m.kit.fits(if single { 1 } else { 2 }) {
        return;
    }
    let skull = Skull::of(&m.kit.body.parts[usize::from(head)], m.guild);
    let at = skull.at(root(&skull.face, style, along), turn);
    let socket = match single {
        true => Vec3::new(0.0, at.y, at.z),
        false => at,
    };
    let extent = Vec3::new(w * size.x, length, w * size.x);
    let horn = piece(PartKind::Horn, ShapeKind::Spike, extent)
        .at(socket)
        .turned(aim(Vec3::from_array(dir)))
        .of(1, 1.0);
    if single {
        m.kit.add(Some(head), horn);
    } else {
        m.kit.pair([head; 2], horn);
    }
    m.kit.feature(FeatureKind::Horn, length, 1);
}
