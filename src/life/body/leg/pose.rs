//! The rest pose of a leg: where its foot stands and how each of its bones is turned to reach it.

use bevy::math::{Quat, Vec3};

use super::LegSpec;
use super::tune::{LANE, WIDEST};
use crate::life::body::Knee;
use crate::life::body::frame::{aim, frame};
use crate::life::body::kit::Kit;

/// Returns the knee of a two bone limb from `hip` to `target` with bone lengths `bones`, bent toward `pole`.
fn bend(hip: Vec3, target: Vec3, (a, b): (f32, f32), pole: Vec3) -> Vec3 {
    let d = target - hip;
    let dist = d.length().clamp(1e-4, (a + b) * 0.999);
    let dir = d.normalize_or(Vec3::NEG_Y);
    let side = pole
        .reject_from(dir)
        .normalize_or(dir.any_orthonormal_vector());
    let cos = ((a * a + dist * dist - b * b) / (2.0 * a * dist)).clamp(-1.0, 1.0);
    hip + (dir * cos + side * (1.0 - cos * cos).sqrt()) * a
}

/// Returns the rest rotations of the thigh, shin and foot of the right leg, and its foot rest point.
pub(super) fn pose(kit: &Kit, parent: u8, spec: &LegSpec) -> ([Quat; 3], Vec3) {
    let (at, turn) = frame(&kit.body.parts, usize::from(parent));
    let hip = at + turn * spec.hip;
    let rest = Vec3::new(hip.x, 0.0, hip.z) + spec.out;
    let [a, b, c] = spec.bones;
    let room = (WIDEST * (a + b + c)).powi(2) - hip.y * hip.y - (rest.z - hip.z).powi(2);
    let lane = (LANE * spec.radius).min(hip.x + room.max(0.0).sqrt());
    let rest = rest.with_x(rest.x.max(lane));
    let target = rest + Vec3::Y * c;
    let pole = match spec.knee {
        Knee::Forward => Vec3::NEG_Z,
        Knee::Back => Vec3::Z,
        Knee::Out => Vec3::Y + spec.out.normalize_or_zero(),
    };
    let knee = bend(hip, target, (a, b), pole);
    let thigh = aim(turn.inverse() * (knee - hip));
    let shin = aim((turn * thigh).inverse() * (target - knee));
    let foot = aim((turn * thigh * shin).inverse() * Vec3::NEG_Y);
    ([thigh, shin, foot], rest)
}
