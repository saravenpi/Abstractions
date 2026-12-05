//! Parts many archetypes share: necks, tails and dorsal sails.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec2, Vec3};

use super::frame::aim;
use super::make::Make;
use super::piece::piece;
use super::sail::stand;
use super::tune::{
    NECK, NECK_CLEAR, NECK_END, NECK_FLAT, NECK_GIRTH, NECK_PITCH, NECK_REACH, PLUME, SAIL_PEAK,
    SAIL_THICK,
};
use super::{FeatureKind, Part, PartKind, ShapeKind};

/// Largest bend per joint of a neck or a tail, in radians.
const BEND: f32 = 0.5;

/// Direction a plain tail leaves the body, in the frame of the torso: back and down.
pub const DROOP: Vec3 = Vec3::new(0.0, -0.4, 1.0);

/// Direction the tail of a low body leaves it, in the frame of the torso: back and a little up, so it
/// lies out behind over the ground instead of into it.
pub const LEVEL: Vec3 = Vec3::new(0.0, 0.12, 1.0);

/// Returns `count` hanging links of `kind`, each `length` long and `girth` wide and deep at the root of
/// the chain, the first at `socket` pointing along `dir` in the parent frame and each next one bent by
/// `curl` radians about X. `form` gives each link its girth over that of the root and its taper.
fn links(
    kind: PartKind,
    (socket, dir): (Vec3, Vec3),
    (count, length, girth): (usize, f32, Vec2),
    curl: f32,
    form: impl Fn(usize) -> (f32, f32),
) -> Vec<Part> {
    let size = Vec3::new(girth.x, length, girth.y);
    (0..count)
        .map(|i| {
            let (at, rest) = match i {
                0 => (socket, aim(dir)),
                _ => (Vec3::new(0.0, -length, 0.0), Quat::from_rotation_x(curl)),
            };
            let (scale, taper) = form(i);
            piece(kind, ShapeKind::Taper, size * Vec3::new(scale, 1.0, scale))
                .at(at)
                .turned(rest)
                .of(0, taper)
        })
        .collect()
}

/// Adds a neck of `count` links and total `length` under `parent`, from `socket` along `dir`: deeper
/// than wide, half as deep at its root as the chest it leaves, and tapering link by link to the width
/// of the head, a long neck further than a short one. It is never so short that the head would sit in
/// the chest. The guild shortens, thickens and lowers the neck of a predator and lengthens and raises
/// the neck of a grazer (`NECK_REACH`, `NECK_GIRTH`, `NECK_PITCH`). Returns the index of its last
/// link and the length of one link.
pub fn neck(
    m: &mut Make,
    parent: u8,
    (socket, dir): (Vec3, Vec3),
    (count, length): (usize, f32),
) -> (u8, f32) {
    let host = m.kit.body.parts[usize::from(parent)].size;
    let thick = m.diet(NECK_GIRTH);
    let dir = Quat::from_rotation_x(m.diet(NECK_PITCH)) * dir;
    let wide = (NECK.0 * m.t.size * m.t.hide).max(NECK_FLAT * NECK.1 * host.y) * thick;
    let length = (length * m.diet(NECK_REACH)).max(0.5 * wide + NECK_CLEAR * host.z);
    let wide = wide.min(0.8 * length);
    let deep = (NECK.1 * host.y * thick).min(0.8 * length).max(wide);
    let link = length / count as f32;
    let end = if count > 2 { NECK_END.1 } else { NECK_END.0 };
    let at = |k: usize| 1.0 + (end - 1.0) * k as f32 / count as f32;
    let form = |i: usize| (at(i), at(i + 1) / at(i));
    let girth = (count, link, Vec2::new(wide, deep));
    let parts = links(PartKind::Neck, (socket, dir), girth, -0.15, form);
    let chain = m.kit.chain(Some(parent), &parts, BEND);
    let tip = chain.parts.last().copied().unwrap_or(parent);
    m.kit.body.neck = Some(chain);
    if length > 0.3 * m.t.size {
        m.kit.feature(FeatureKind::Neck, length, 0);
    }
    (tip, link)
}

/// Adds a tail of up to `count` links and total `length` under `parent` from `socket` along `dir`, if
/// it fits, with a pair of spikes at the tip for some and a plume for others: a thin round lobe of
/// the hide that carries the tail on along its axis, in the upright plane through it.
pub fn tail(m: &mut Make, parent: u8, (socket, dir): (Vec3, Vec3), (count, length): (usize, f32)) {
    let count = (1..=count).rev().find(|&c| m.kit.fits(c)).unwrap_or(0);
    if count == 0 {
        return;
    }
    let link = length / count as f32;
    let girth = (count, link, Vec2::splat(0.09 * m.t.size));
    let form = |i: usize| (1.0 - 0.15 * i as f32, 0.8);
    let parts = links(PartKind::Tail, (socket, dir), girth, 0.2, form);
    let chain = m.kit.chain(Some(parent), &parts, BEND);
    let tip = chain.parts.last().copied().unwrap_or(parent);
    m.kit.body.tail = Some(chain);
    m.kit.feature(FeatureKind::Tail, length, 0);
    if m.kit.fits(2) && m.chance(0.25) {
        club(m, tip, link);
    } else if m.kit.fits(1) && m.chance(0.45) {
        let plume = piece(PartKind::Plate, ShapeKind::Fan, PLUME * m.t.size)
            .at(Vec3::new(0.0, -link, 0.0))
            .of(0, 0.5);
        m.kit.add(Some(tip), plume);
    }
}

/// Adds a pair of heavy lateral tail spikes or clubs near the end of tail link `tip` of length `link`.
pub fn club(m: &mut Make, tip: u8, link: f32) {
    if !m.kit.fits(2) {
        return;
    }
    let width = 0.09 * m.t.size;
    let spike = piece(
        PartKind::Horn,
        ShapeKind::Spike,
        Vec3::new(0.45 * width, 2.2 * width, 0.45 * width),
    )
    .at(Vec3::new(0.0, -0.8 * link, 0.0))
    .turned(aim(Vec3::new(1.0, 0.0, 0.3)));
    m.kit.pair([tip; 2], spike.of(1, 1.0));
    m.kit.feature(FeatureKind::Spike, 2.2 * width, 1);
}

/// Adds a dorsal sail along `torso` of extent `extent` on one body in four, if it fits. A back carries
/// one dorsal feature at most: the pair of slabs and the pair of shoulder spines some bodies also drew
/// here stood on the hide like things set down on it, and are gone.
pub fn finback(m: &mut Make, torso: u8, extent: Vec3) {
    if m.rng.below(4) == 1 {
        sail(m, torso, extent, 0.28 * m.t.size * m.t.append);
    }
}

/// Adds a dorsal sail `height` tall along the centre of `torso` of extent `extent`, if it fits: a fleshy
/// base [`SAIL_THICK`] of the torso wide along the spine, from behind the shoulders to the hips. It is
/// laid level here, and fitted to the back line once the trunk of the body is known (`feature`).
pub fn sail(m: &mut Make, torso: u8, extent: Vec3, height: f32) {
    if !m.kit.fits(1) {
        return;
    }
    let size = Vec3::new(SAIL_THICK * extent.x, height, 0.6 * extent.z);
    let fin = piece(PartKind::Plate, ShapeKind::Fan, size)
        .at(Vec3::new(0.0, 0.42 * extent.y, 0.05 * extent.z))
        .turned(stand(Vec3::Y, Vec3::Z));
    m.kit.add(Some(torso), fin.of(1, SAIL_PEAK));
    m.kit.feature(FeatureKind::Plate, height, 1);
}

/// Returns the rest rotation that lays a fan flat across the body while it points along `dir`.
pub fn flat(dir: Vec3) -> Quat {
    aim(dir) * Quat::from_rotation_y(FRAC_PI_2)
}
