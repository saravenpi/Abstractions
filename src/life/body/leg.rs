//! Legs: a pair of two or three bone legs, posed at rest with the foot on the ground under the hip, or
//! out from it far enough that the two feet of a pair stand apart.

use bevy::math::{Quat, Vec3};

use super::frame::{aim, frame};
use super::kit::Kit;
use super::piece::piece;
use super::sink::sink;
use super::{Knee, Leg, Part, PartKind, ShapeKind};

/// Hip to rest foot distance over the leg length of a sprawling or many-legged body, whatever its
/// mass, inside the 0.6 to 0.95 the motion model can reach: a lizard, a spider or a crab holds its
/// legs bent out to the side. Upright legs stand by the mass of their body instead (`Traits::stand`).
pub const REACH: f32 = 0.8;

/// Least distance of a rest foot from the midline, in thigh radii: two feet of a pair stand apart by
/// more than their shins are wide, so a pair of thick legs under a narrow body does not rub.
const LANE: f32 = 2.0;

/// Longest hip to rest foot distance over the leg length a foot is moved out to for its lane, inside
/// the 0.95 the motion model can reach.
const WIDEST: f32 = 0.9;

/// Thigh radius over the distance between two neighbouring hips of a many-legged body: two thighs of
/// [`HAUNCH`] times this radius at the root fit side by side with room.
const SPACE: f32 = 0.35;

/// Most distance along the body between the hips of two neighbouring legs of one side, in hip heights,
/// for a body whose feet would otherwise meet in its stride. Under the 1 hip height at which the motion
/// model has the legs of a side step together (`fauna::motion::tune::PACE`), with room, so such a body
/// paces and its legs of a side swing side by side.
pub const PACED: f32 = 0.8;

/// Root width of a thigh over its plain width: the haunch or the shoulder, wide where it joins the
/// body and narrowing to the knee.
const HAUNCH: f32 = 1.3;

/// One pair of legs, described by its right leg.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LegSpec {
    /// Hip socket of the right leg in the frame of the parent part.
    pub hip: Vec3,
    /// Bone lengths: thigh, shin, and foot or 0 for a two bone leg.
    pub bones: [f32; 3],
    /// Thigh radius. The shin and the foot are thinner.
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

/// Returns the direction the knee of `spec` points to.
fn pole(spec: &LegSpec) -> Vec3 {
    match spec.knee {
        Knee::Forward => Vec3::NEG_Z,
        Knee::Back => Vec3::Z,
        Knee::Out => Vec3::Y + spec.out.normalize_or_zero(),
    }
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
    let knee = bend(hip, target, (a, b), pole(spec));
    let thigh = aim(turn.inverse() * (knee - hip));
    let shin = aim((turn * thigh).inverse() * (target - knee));
    let foot = aim((turn * thigh * shin).inverse() * Vec3::NEG_Y);
    ([thigh, shin, foot], rest)
}

/// Returns the bones of the right leg of `spec` with the rest rotations `turns`, hip first.
fn bones(spec: &LegSpec, turns: [Quat; 3]) -> Vec<Part> {
    let [a, b, c] = spec.bones;
    let r = spec.radius;
    let bone = |kind, shape, (length, width): (f32, f32)| {
        piece(kind, shape, Vec3::new(width, length, width))
    };
    let mut out = vec![
        bone(PartKind::Thigh, spec.shapes[0], (a, 2.0 * HAUNCH * r))
            .at(spec.hip)
            .of(0, 0.75 / HAUNCH),
        bone(PartKind::Shin, spec.shapes[1], (b, 1.5 * r))
            .at(Vec3::NEG_Y * a)
            .of(0, if c > 0.0 { 0.6 } else { 0.7 }),
    ];
    if c > 0.0 {
        out.push(
            bone(PartKind::Foot, ShapeKind::Taper, (c, 0.95 * r))
                .at(Vec3::NEG_Y * b)
                .of(0, 0.9),
        );
    }
    out.iter()
        .zip(turns)
        .map(|(part, rest)| part.turned(rest))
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
    let spec = &LegSpec { hip, ..*spec };
    let (turns, rest) = pose(kit, parent, spec);
    let mut above = [parent; 2];
    let mut pairs = Vec::with_capacity(3);
    for part in bones(spec, turns) {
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
