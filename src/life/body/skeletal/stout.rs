//! Stout and long-legged skeletal archetypes: the heavy rhino, boar or bear, and the tall-legged,
//! short-necked deer or antelope.

use bevy::math::Vec3;

use super::super::FeatureKind;
use super::super::head::{head, horns, jawed};
use super::super::make::Make;
use super::super::trunk::{DROOP, neck, tail};
use super::LEG;
use super::giants::has;
use super::girdle::four;
use super::torso::{draw, dress};
use super::tune::{BRUTE, CURSOR, DEER, HEADS, MAMMAL};

/// Builds a heavy brute: a boxy or shoulder-humped body on short thick legs, a big head carried low
/// on a short neck, horns on most and a short tail.
pub(super) fn brute(m: &mut Make) {
    let (s, girth) = (m.t.size, m.t.round * m.t.hide);
    let extent = BRUTE * Vec3::new(girth, girth, m.vary(0.1)) * s;
    let leg = 0.62 * LEG * s * m.t.reach * m.vary(0.1);
    let trunk = draw(m, [0, 3, 0, 2]);
    let (torso, extent) = four(m, trunk.part(extent), (leg, 0.07 * s * m.t.thick), &MAMMAL);
    dress(m, torso, extent, trunk);
    let socket = Vec3::new(0.0, 0.05 * extent.y, -0.44 * extent.z);
    let (tip, link) = neck(
        m,
        torso,
        (socket, Vec3::new(0.0, -0.1, -1.0)),
        (1, 0.23 * s * m.t.append),
    );
    let skull = head(m, tip, Vec3::new(0.0, -link, 0.0), HEADS[10] * extent.z);
    if !has(m, FeatureKind::Horn) && !jawed(m.guild) && m.chance(0.6) {
        horns(m, skull, Vec3::splat(0.34 * s), 1.2);
    }
    let back = Vec3::new(0.0, 0.2 * extent.y, 0.46 * extent.z);
    tail(m, torso, (back, DROOP), (1, 0.25 * s * m.t.append));
}

/// Builds a tall-legged deer or antelope: a compact body high on long straight legs that pace, a short
/// neck that holds the head up, horns on most and a short tail.
pub(super) fn deer(m: &mut Make) {
    let (s, girth) = (m.t.size, m.t.round * m.t.hide);
    let extent = DEER * Vec3::new(girth, girth, 1.0) * s;
    let leg = 1.15 * LEG * s * m.t.reach * m.vary(0.1);
    let trunk = draw(m, [3, 0, 1, 0]);
    let (torso, extent) = four(m, trunk.part(extent), (leg, 0.04 * s * m.t.thick), &CURSOR);
    dress(m, torso, extent, trunk);
    let socket = Vec3::new(0.0, 0.3 * extent.y, -0.42 * extent.z);
    let (tip, link) = neck(
        m,
        torso,
        (socket, Vec3::new(0.0, 0.9, -0.7)),
        (1, 0.32 * s * m.t.append),
    );
    let skull = head(m, tip, Vec3::new(0.0, -link, 0.0), HEADS[12] * extent.z);
    if !has(m, FeatureKind::Horn) && !jawed(m.guild) && m.chance(0.6) {
        horns(m, skull, Vec3::splat(0.24 * s), 1.6);
    }
    let back = Vec3::new(0.0, 0.25 * extent.y, 0.46 * extent.z);
    tail(m, torso, (back, DROOP), (1, 0.12 * s * m.t.append));
}
