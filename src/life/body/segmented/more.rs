//! Further segmented archetypes: the rearing mantid stalker and the eight-legged arachnid, and the
//! abdomen an insect or a spider carries behind the front body its legs grow from.

use bevy::math::Vec3;

use super::feelers;
use super::tune::{ARACHNID_ABDOMEN, ARACHNID_FAN, ARACHNID_LEG, MANTID_FAN, MANTID_LEG, WAIST};
use crate::life::body::frame::aim;
use crate::life::body::head::head;
use crate::life::body::leg::joint::{crouch, jointed, rooted, slender};
use crate::life::body::leg::spaced;
use crate::life::body::make::Make;
use crate::life::body::piece::piece;
use crate::life::body::{FeatureKind, PartKind, ShapeKind};

/// Adds the raised prothorax, strike claws, head and feelers of a mantid onto `torso`.
fn thorax(m: &mut Make, torso: u8, ext: Vec3, s: f32) {
    let reach = 0.52 * s * m.t.append;
    let neck = piece(
        PartKind::Neck,
        ShapeKind::Taper,
        Vec3::new(0.16 * s, reach, 0.16 * s),
    );
    let pose = (
        Vec3::new(0.0, 0.25 * ext.y, -0.42 * ext.z),
        aim(Vec3::new(0.0, 1.0, -0.35)),
    );
    let chest = m
        .kit
        .add(Some(torso), neck.at(pose.0).turned(pose.1).of(0, 0.85));
    let claw = piece(
        PartKind::Horn,
        ShapeKind::Spike,
        Vec3::new(0.08, 0.46, 0.1) * s,
    );
    let arm = (
        Vec3::new(0.11 * s, -0.75 * reach, 0.0),
        aim(Vec3::new(0.35, -0.85, -1.0)),
    );
    m.kit
        .pair([chest; 2], claw.at(arm.0).turned(arm.1).of(1, 1.0));
    m.kit.feature(FeatureKind::Spike, 0.46 * s, 1);
    let face = head(m, chest, Vec3::new(0.0, -reach, 0.0), 0.26 * s);
    feelers(m, face, 0.26 * s);
}

/// Returns the extent of the abdomen of the body in `m`, whose width, height and length over the
/// body length scale are `shares`: wider on a round build, deeper under a thick hide.
pub(super) fn hind(m: &Make, shares: [f32; 3]) -> Vec3 {
    Vec3::new(shares[0] * m.t.round, shares[1] * m.t.hide, shares[2]) * m.t.size
}

/// Returns how far in metres the belly of a body hangs under its hips: the underside of its front
/// body of extent `front`, whose hips are at its middle, or of its abdomen of extent `hind`.
pub(super) fn belly(front: Vec3, hind: Vec3) -> f32 {
    (0.5 * front.y).max(0.5 * hind.y - WAIST.0 * front.y)
}

/// Adds the abdomen of extent `hind` behind the front body `torso` of extent `front`: the round hind
/// body of an insect or a spider, which carries no legs.
pub(super) fn abdomen(m: &mut Make, torso: u8, front: Vec3, hind: Vec3) {
    let socket = Vec3::new(0.0, WAIST.0 * front.y, WAIST.1 * front.z);
    let part = piece(PartKind::Segment, ShapeKind::Ball, hind).at(socket);
    m.kit.add(Some(torso), part);
}

/// Builds a rearing mantid stalker: a low abdomen on four jointed walking legs behind an upright
/// prothorax carrying a pair of forward-folded raptorial strike limbs and a crested head.
pub(super) fn mantid(m: &mut Make) {
    let s = m.t.size;
    let ext = Vec3::new(0.34 * m.t.round, 0.24 * m.t.hide, 0.68) * s;
    let leg = MANTID_LEG * s * m.t.reach * m.vary(0.1);
    let stand = crouch(leg, 0.5 * ext.y);
    let body = piece(PartKind::Torso, ShapeKind::Ball, ext);
    let torso = m.kit.add(None, body.at(Vec3::Y * stand.hip));
    let gap = stand.gap(0.3 * ext.z);
    let radius = spaced(slender(ext.x, m.t.thick), gap);
    for (rank, side) in [(0u8, -1.0), (1, 1.0)] {
        let hip = Vec3::new(0.36 * ext.x, 0.0, 0.05 * ext.z + 0.5 * side * gap);
        let spec = stand.pair(hip, radius, (MANTID_FAN * side, rank));
        jointed(&mut m.kit, torso, &spec);
    }
    thorax(m, torso, ext, s);
}

/// Builds an arachnid: a front body that carries four pairs of long jointed legs fanned round it,
/// their knees over its back, and a larger round abdomen behind. Its legs are thinned by one share on
/// every world for the hips of its front pairs as they are seated: sunk into the round front body,
/// they come nearer each other. The share is that of a body of plain limb thickness, so the legs still
/// thicken with gravity.
pub(in crate::life::body) fn arachnid(m: &mut Make) {
    let s = m.t.size;
    let extent = Vec3::new(0.42 * m.t.round, 0.3 * m.t.hide, 0.46) * s;
    let hind = hind(m, ARACHNID_ABDOMEN);
    let leg = ARACHNID_LEG * s * m.t.reach * m.vary(0.1);
    let stand = crouch(leg, belly(extent, hind));
    let dome = piece(PartKind::Torso, ShapeKind::Ball, extent).at(Vec3::Y * stand.hip);
    let gap = stand.gap(0.24 * extent.z);
    let hip = |k: f32| Vec3::new(0.36 * extent.x, 0.0, (k - 0.2) * gap);
    let plain = slender(extent.x, 1.0);
    let seated = |k: f32| rooted(&dome, hip(k), plain);
    let thin = spaced(plain, seated(-1.5).distance(seated(-0.5))) / plain;
    let radius = thin * slender(extent.x, m.t.thick);
    let torso = m.kit.add(None, dome);
    abdomen(m, torso, extent, hind);
    for rank in 0..4u8 {
        let k = f32::from(rank) - 1.5;
        let spec = stand.pair(hip(k), radius, (ARACHNID_FAN * k / 1.5, rank));
        jointed(&mut m.kit, torso, &spec);
    }
    let face = Vec3::new(0.0, -0.05 * extent.y, -0.46 * extent.z);
    let index = head(m, torso, face, 0.24 * s);
    feelers(m, index, 0.24 * s);
}
