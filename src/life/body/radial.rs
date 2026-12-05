//! Radial archetypes: the floating jelly bell with its tentacles and the star walker on its arms.

use std::f32::consts::TAU;

use bevy::math::{Quat, Vec3};

use super::frame::{aim, mirror};
use super::leg::joint::{crouch, jointed, slender};
use super::leg::spaced;
use super::leg::tune::{STAR_ARM, STAR_HIP, STAR_LEG};
use super::make::Make;
use super::piece::piece;
use super::{Part, PartKind, ShapeKind};
use crate::life::Habitat;

/// Number of radial archetypes.
pub const COUNT: u8 = 2;

/// Largest bend per joint of a tentacle, in radians.
const BEND: f32 = 0.8;

/// Builds radial archetype `archetype`: 0 floating jelly, 1 star walker.
pub fn build(m: &mut Make, archetype: u8) {
    match archetype % COUNT {
        0 => jelly(m),
        _ => star(m),
    }
}

/// Returns the directions in the ground plane of the arms on the right side of a body with `count` arms,
/// from front to back. Arms sit half a step off the axis, so each one has a twin on the left.
fn spokes(count: usize) -> Vec<Vec3> {
    (0..count / 2)
        .map(|i| (i as f32 + 0.5) * TAU / count as f32)
        .map(|angle| Vec3::new(angle.sin(), 0.0, -angle.cos()))
        .collect()
}

/// Returns the links of one tentacle on the right side hanging from `socket` toward `dir`.
fn tentacle(socket: Vec3, dir: Vec3, (count, link, width): (usize, f32, f32)) -> Vec<Part> {
    (0..count)
        .map(|i| {
            let (at, rest) = match i {
                0 => (socket, aim(dir)),
                _ => (Vec3::new(0.0, -link, 0.0), Quat::IDENTITY),
            };
            let thin = width * (1.0 - 0.25 * i as f32);
            let size = Vec3::new(thin, link, thin);
            let part = piece(PartKind::Tentacle, ShapeKind::Taper, size)
                .at(at)
                .turned(rest)
                .of(0, 0.7);
            Part { side: 1, ..part }
        })
        .collect()
}

/// Builds a jelly: a bell floating over the ground, or high in the air for a gas bag, trailing tentacles.
fn jelly(m: &mut Make) {
    let s = m.t.size;
    let extent = Vec3::new(s * m.t.round, 0.6 * s, s * m.t.round);
    let count = if m.chance(0.5) { 4 } else { 6 };
    let links = if count == 4 { 3 } else { 2 };
    let length = 1.2 * s * m.t.append * m.vary(0.15);
    let lift = if m.habitat == Habitat::Air {
        2.0 * s
    } else {
        0.0
    };
    let bell =
        piece(PartKind::Bell, ShapeKind::Ball, extent).at(Vec3::Y * (length + 0.3 * s + lift));
    let bell = m.kit.add(None, bell.of(0, 1.0));
    for dir in spokes(count) {
        let socket = Vec3::new(
            0.4 * extent.x * dir.x,
            -0.3 * extent.y,
            0.4 * extent.z * dir.z,
        );
        let links = tentacle(
            socket,
            dir * 0.3 + Vec3::NEG_Y,
            (links, length / links as f32, 0.07 * s),
        );
        let left: Vec<Part> = links.iter().map(|&p| mirror(p)).collect();
        let left = m.kit.chain(Some(bell), &left, BEND);
        let right = m.kit.chain(Some(bell), &links, BEND);
        m.kit.body.tentacles.extend([left, right]);
    }
}

/// Builds a star walker: a flat disc on four or six arms that arch up from under its rim and come
/// down to the ground around it, each narrowing to a blunt tip. The arms grow from close enough to
/// the middle of the disc that those of a side step together.
fn star(m: &mut Make) {
    let s = m.t.size;
    let extent = Vec3::new(0.5 * s, 0.2 * s, 0.5 * s) * m.t.round;
    let count = if m.chance(0.5) { 4 } else { 6 };
    let drop = -0.2 * extent.y;
    let stand = crouch(
        STAR_LEG * s * m.t.reach * m.vary(0.1),
        0.5 * extent.y + drop,
    );
    let disc = piece(PartKind::Torso, ShapeKind::Ball, extent).at(Vec3::Y * (stand.hip - drop));
    let disc = m.kit.add(None, disc);
    let spokes = spokes(count);
    let step = (spokes[0].z - spokes[1].z).abs() * extent.x;
    let rim = stand.gap(STAR_HIP * step) / step.max(1e-4);
    let chord = 2.0 * rim * extent.x * (std::f32::consts::PI / count as f32).sin();
    let radius = spaced(slender(STAR_ARM * extent.x, m.t.thick), chord);
    for (rank, dir) in spokes.into_iter().enumerate() {
        let hip = dir * rim * extent.x + Vec3::Y * drop;
        let spec = stand.pair(hip, radius, (dir.z / dir.x, rank as u8));
        jointed(&mut m.kit, disc, &spec);
    }
}
