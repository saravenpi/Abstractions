//! Legs: a pair of two or three bone legs, posed at rest with the foot on the ground under the hip, or
//! out from it far enough that the two feet of a pair stand apart. An upright three-bone leg is thick
//! at the thigh, thinner at the shin and thin at the cannon (`tune`).

pub mod tune;

use bevy::math::{Quat, Vec3};

use super::frame::{aim, frame};
use super::kit::Kit;
use super::piece::piece;
use super::sink::sink;
use super::{Knee, Leg, Part, PartKind, ShapeKind};

pub use self::tune::{DRUM, LANE, PACED, REACH};
use self::tune::{HAUNCH, JOINTED, SPACE, TWO, UPRIGHT, WIDEST, Width};

/// One pair of legs, described by its right leg.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LegSpec {
    /// Hip socket of the right leg in the frame of the parent part.
    pub hip: Vec3,
    /// Bone lengths: thigh, shin, and foot or 0 for a two bone leg.
    pub bones: [f32; 3],
    /// Thigh radius, the unit the widths of every bone are given in (`tune`).
    pub radius: f32,
    /// Which way the knee bends.
    pub knee: Knee,
    /// Offset of the right foot at rest from the ground straight under the hip, in the body frame.
    pub out: Vec3,
    /// Order from front to back, 0 for the front pair.
    pub rank: u8,
    /// Shapes of the thigh and the shin: tapers, or spikes for thin insect legs.
    pub shapes: [ShapeKind; 2],
}

/// Returns the hip height of a leg of length `leg` whose foot rests `stand` of its length from the hip
/// and `splay` metres out from under it.
pub fn stance(stand: f32, leg: f32, splay: f32) -> f32 {
    let reach = stand * leg;
    (reach * reach - splay * splay).max(0.0).sqrt()
}

/// Returns the thigh radius `radius` of a many-legged body, thinned when its neighbouring hips are only
/// `gap` metres apart, so that its legs do not grow into each other at the root.
pub fn spaced(radius: f32, gap: f32) -> f32 {
    radius.min(SPACE * gap)
}

/// Returns `hip` in the frame of the `body` part it grows from, sunk inside it by the root radius of a
/// thigh of plain radius `radius`. Builders seat a hip before they set the body's height over the
/// ground, so the legs keep their reach.
pub fn seat(body: &Part, hip: Vec3, radius: f32) -> Vec3 {
    sink(body, hip, HAUNCH * radius)
}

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
fn pose(kit: &Kit, parent: u8, spec: &LegSpec) -> ([Quat; 3], Vec3) {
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

/// Returns the bones of the right leg of `spec` with the rest rotations `turns`, hip first, as thick
/// as `widths` gives, or without them as [`UPRIGHT`] gives for a three-bone leg that bends forward or
/// back and round as [`JOINTED`] or [`TWO`] otherwise.
fn bones(spec: &LegSpec, turns: [Quat; 3], widths: Option<&[Width; 3]>) -> Vec<Part> {
    let [a, b, c] = spec.bones;
    let plain = match (c > 0.0, spec.knee) {
        (false, _) => TWO,
        (true, Knee::Out) => JOINTED,
        (true, _) => UPRIGHT,
    };
    let (count, rows) = (
        if c > 0.0 { 3 } else { 2 },
        widths.copied().unwrap_or(plain),
    );
    let kinds = [PartKind::Thigh, PartKind::Shin, PartKind::Foot];
    let shapes = [spec.shapes[0], spec.shapes[1], ShapeKind::Taper];
    let sockets = [spec.hip, Vec3::NEG_Y * a, Vec3::NEG_Y * b];
    (0..count)
        .map(|k| {
            let [side, fore, taper] = rows[k];
            let size = Vec3::new(side * spec.radius, spec.bones[k], fore * spec.radius);
            piece(kinds[k], shapes[k], size)
                .at(sockets[k])
                .of(0, taper)
                .turned(turns[k])
        })
        .collect()
}

/// Adds the pair of legs `spec` under `parent`, left leg first, and lists both legs. The hip is first
/// sunk inside the parent by the root radius of the thigh.
pub fn legs(kit: &mut Kit, parent: u8, spec: &LegSpec) {
    let hip = kit
        .body
        .parts
        .get(usize::from(parent))
        .map_or(spec.hip, |host| seat(host, spec.hip, spec.radius));
    set(kit, parent, &LegSpec { hip, ..*spec }, None);
}

/// Adds the pair of legs `spec` under `parent`, left leg first, and lists both legs, the hip where
/// `spec` puts it: for a builder that seats its hips itself. Its bones are as thick as `widths`
/// gives, or as the kind of leg asks without them.
pub fn set(kit: &mut Kit, parent: u8, spec: &LegSpec, widths: Option<&[Width; 3]>) {
    let (turns, rest) = pose(kit, parent, spec);
    let mut above = [parent; 2];
    let mut pairs = Vec::with_capacity(3);
    for part in bones(spec, turns, widths) {
        above = kit.pair(above, part);
        pairs.push(above);
    }
    let lengths: Vec<f32> = spec.bones.into_iter().filter(|&l| l > 0.0).collect();
    for (index, side) in [(0, -1i8), (1, 1)] {
        kit.body.legs.push(Leg {
            bones: pairs.iter().map(|pair| pair[index]).collect(),
            lengths: lengths.clone(),
            rest: rest * Vec3::new(f32::from(side), 1.0, 1.0),
            knee: spec.knee,
            side,
            rank: spec.rank,
        });
    }
}
