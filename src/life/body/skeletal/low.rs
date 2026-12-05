//! Low skeletal archetypes: the sprawling lizard or crocodile, the long low weasel and the shelled
//! tortoise or armadillo.

use bevy::math::Vec3;

use super::super::feature::armour;
use super::super::head::head;
use super::super::leg::{LegSpec, REACH, legs, spaced, stance};
use super::super::make::Make;
use super::super::trunk::{DROOP, LEVEL, neck, tail};
use super::super::{Knee, Part, ShapeKind};
use super::girdle::four;
use super::torso::{Trunk, draw, dress, shell};
use super::tune::{COLUMN, HEADS, MAMMAL};

/// Adds the long low torso `body` on two pairs of short legs of length `leg` that sprawl out to the
/// sides with their knees up, as the legs of a lizard do. Returns the torso index.
fn sprawl(m: &mut Make, body: Part, leg: f32) -> u8 {
    let (s, extent) = (m.t.size, body.size);
    let splay = 0.4 * leg;
    let torso = m
        .kit
        .add(None, body.at(Vec3::Y * stance(REACH, leg, splay)));
    let mut spec = LegSpec {
        hip: Vec3::new(0.38 * extent.x, 0.0, 0.0),
        bones: [0.45 * leg, 0.55 * leg, 0.0],
        radius: spaced(0.045 * s * m.t.thick, 0.6 * extent.z),
        knee: Knee::Out,
        out: Vec3::X * splay,
        rank: 0,
        shapes: [ShapeKind::Taper; 2],
    };
    for (rank, z) in [-0.3, 0.3].into_iter().enumerate() {
        (spec.hip.z, spec.rank) = (z * extent.z, rank as u8);
        legs(&mut m.kit, torso, &spec);
    }
    torso
}

/// Builds a sprawling lizard or crocodile: a long low barrel on four splayed legs, a flat head on a
/// short neck held level, a long tail laid out behind and, on some, a row of low plates down the back.
pub(super) fn sprawler(m: &mut Make) {
    let (s, girth) = (m.t.size, m.t.round * m.t.hide);
    let extent = Vec3::new(0.3 * s * girth, 0.2 * s * girth, 0.8 * s * m.vary(0.1));
    let leg = 0.42 * s * m.t.reach * m.vary(0.1);
    let torso = sprawl(m, Trunk::Round.part(extent), leg);
    let socket = Vec3::new(0.0, 0.1 * extent.y, -0.44 * extent.z);
    let at = (socket, Vec3::new(0.0, 0.15, -1.0));
    let (tip, link) = neck(m, torso, at, (1, 0.16 * s * m.t.append));
    head(m, tip, Vec3::new(0.0, -link, 0.0), HEADS[8] * extent.z);
    let back = Vec3::new(0.0, 0.0, 0.46 * extent.z);
    tail(m, torso, (back, LEVEL), (3, 0.95 * s * m.t.append));
    if m.chance(0.5) {
        armour(m);
    }
}

/// Builds a long low weasel: a long round or teardrop body on four short three-bone legs, a head
/// on a short neck held forward and a long tail laid out behind.
pub(super) fn weasel(m: &mut Make) {
    let (s, girth) = (m.t.size, m.t.round * m.t.hide);
    let extent = Vec3::new(0.26 * s * girth, 0.22 * s * girth, 0.85 * s * m.vary(0.1));
    let leg = 0.4 * s * m.t.reach * m.vary(0.1);
    let trunk = draw(m, [3, 0, 2, 0]);
    let (torso, extent) = four(m, trunk.part(extent), (leg, 0.036 * s * m.t.thick), &MAMMAL);
    dress(m, torso, extent, trunk);
    let socket = Vec3::new(0.0, 0.2 * extent.y, -0.44 * extent.z);
    let (tip, link) = neck(
        m,
        torso,
        (socket, Vec3::new(0.0, 0.5, -1.0)),
        (1, 0.24 * s * m.t.append),
    );
    head(m, tip, Vec3::new(0.0, -link, 0.0), HEADS[9] * extent.z);
    let back = Vec3::new(0.0, 0.1 * extent.y, 0.46 * extent.z);
    tail(m, torso, (back, LEVEL), (2, 0.6 * s * m.t.append));
}

/// Builds a shelled tortoise or armadillo: a round body under a domed shell on four short legs, a
/// head on a short neck that reaches out from under the shell, and a stub or a longer tail.
pub(super) fn shelled(m: &mut Make) {
    let (s, girth) = (m.t.size, m.t.round * m.t.hide);
    let extent = Vec3::new(0.42 * s * girth, 0.3 * s * girth, 0.7 * s * m.vary(0.1));
    let leg = 0.42 * s * m.t.reach * m.vary(0.1);
    let (torso, extent) = four(
        m,
        Trunk::Round.part(extent),
        (leg, 0.05 * s * m.t.thick),
        &COLUMN,
    );
    shell(m, torso, extent);
    let socket = Vec3::new(0.0, 0.0, -0.44 * extent.z);
    let (tip, link) = neck(
        m,
        torso,
        (socket, Vec3::new(0.0, 0.3, -1.0)),
        (1, 0.24 * s * m.t.append),
    );
    head(m, tip, Vec3::new(0.0, -link, 0.0), HEADS[11] * extent.z);
    let (count, long) = if m.chance(0.4) { (2, 0.45) } else { (1, 0.15) };
    let back = Vec3::new(0.0, 0.0, 0.46 * extent.z);
    tail(m, torso, (back, DROOP), (count, long * s * m.t.append));
}
