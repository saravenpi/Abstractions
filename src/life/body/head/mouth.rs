//! What the diet puts at the mouth of a head: a lower jaw that fits under the skull, a beak, a sieve,
//! a gland, or the ear frills of a plant eater whose kin has no ear.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use super::tune::{BEAK_BASE, BEAK_LONG, BEAK_ROOT, DROP, HINGE_Y, JAW_TAPER};
use crate::life::Guild;
use crate::life::body::fine::skull::Skull;
use crate::life::body::frame::aim;
use crate::life::body::make::Make;
use crate::life::body::piece::piece;
use crate::life::body::{FeatureKind, PartKind, ShapeKind};

/// Returns true when a species that eats as `guild` has a lower jaw of its own, which opens.
pub fn jawed(guild: Guild) -> bool {
    matches!(guild, Guild::Hunter | Guild::Ambusher)
}

/// Returns true when a species that eats as `guild` carries a beak on a short face.
pub fn beaked(guild: Guild) -> bool {
    matches!(
        guild,
        Guild::Nectar | Guild::Frugivore | Guild::Granivore | Guild::Scavenger
    )
}

/// Adds the lower jaw of the head `head` whose skull is `skull`: hinged at the back of the skull,
/// behind and below the eye, as long as the skull from there to the chin and no wider than it. Its
/// near skin is the lower part of that same skull, so the closed mouth fits.
pub fn jaw(m: &mut Make, head: u8, skull: &Skull) {
    if !m.kit.fits(1) {
        return;
    }
    let (face, half) = (skull.face, skull.half);
    let (chin, hinge) = (skull.span().0, face.hinge());
    let at = |t: f32, y: f32| Vec3::new(0.0, y * half.y, (2.0 * t - 1.0) * half.z);
    let joint = at(hinge, HINGE_Y);
    let reach = at(chin, 0.5 * (face.lips(chin) + face.chin(chin))) - joint;
    let girth = skull.lower(hinge).1;
    let size = Vec3::new(2.0 * girth.x, reach.length(), 2.0 * girth.y);
    let part = piece(PartKind::Jaw, ShapeKind::Taper, size)
        .at(joint)
        .turned(aim(reach));
    m.kit.add(Some(head), part.of(0, JAW_TAPER));
    m.kit.feature(FeatureKind::Jaw, size.y, 0);
}

/// Adds a beak on the head `head` whose skull is `skull`, rooted inside the front of the head and
/// reaching `scale` head lengths past it.
pub fn beak(m: &mut Make, head: u8, skull: &Skull, scale: f32) {
    if !m.kit.fits(1) {
        return;
    }
    let (face, half) = (skull.face, skull.half);
    let length = 2.0 * (BEAK_ROOT + scale * BEAK_LONG) * half.z;
    let base = 2.0 * BEAK_BASE * Vec3::new(face.tip[0] * half.x, 0.0, face.tip[1] * half.y);
    let part = piece(PartKind::Jaw, ShapeKind::Spike, base + Vec3::Y * length)
        .at(Vec3::new(
            0.0,
            DROP * half.y,
            (2.0 * BEAK_ROOT - 1.0) * half.z,
        ))
        .turned(aim(Vec3::new(0.0, -0.15, -1.0)));
    m.kit.add(Some(head), part.of(1, 1.0));
    m.kit.feature(FeatureKind::Jaw, length, 1);
}

/// Adds a sieve hanging under the mouth of a head of extent `size`: a fan of fringes that strains
/// food from water or air.
pub fn sieve(m: &mut Make, head: u8, size: Vec3) {
    if !m.kit.fits(1) {
        return;
    }
    let part = piece(
        PartKind::Jaw,
        ShapeKind::Fan,
        Vec3::new(0.02, 0.6 * size.y, 0.8 * size.x),
    )
    .at(Vec3::new(0.0, -0.35 * size.y, -0.35 * size.z))
    .turned(aim(Vec3::new(0.0, -1.0, -0.4)) * Quat::from_rotation_y(FRAC_PI_2));
    m.kit.add(Some(head), part.of(1, 1.0));
}

/// Adds a gland on top of a head of extent `size`.
pub fn gland(m: &mut Make, head: u8, size: Vec3) {
    if !m.kit.fits(1) {
        return;
    }
    let radius = 0.3 * size.x;
    let part = piece(PartKind::Blob, ShapeKind::Ball, Vec3::splat(2.0 * radius)).at(Vec3::new(
        0.0,
        0.45 * size.y,
        0.1 * size.z,
    ));
    m.kit.add(Some(head), part.of(2, 1.0));
    m.kit.feature(FeatureKind::Gland, 2.0 * radius, 2);
}

/// Adds a pair of ear frills on the sides of a head of extent `size`.
pub fn frill(m: &mut Make, head: u8, size: Vec3) {
    let frill = piece(
        PartKind::Plate,
        ShapeKind::Fan,
        Vec3::new(0.02, 0.55 * size.y, 0.65 * size.z),
    )
    .at(Vec3::new(0.42 * size.x, 0.28 * size.y, 0.25 * size.z))
    .turned(aim(Vec3::new(0.9, 0.45, 0.35)))
    .of(1, 1.0);
    m.kit.pair([head; 2], frill);
}
