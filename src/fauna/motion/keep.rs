//! Keeping a braced body between its floor and its roof. A crouch, a rear, a fall or a leap moves the
//! whole body about its hips; on a slope, a ledge or under a cave roof that could sink the torso into
//! the ground or lift it through the rock. The torso is moved along the up of its ground just enough
//! to clear both, never deeper or higher than it stood at ease. The joints of a neck and a tail reach
//! for points kept over the floor under each of them and under the roof, so the chains bend instead.
//! The ground is the one the body walks on: in a cave, the floor of its chamber.

use bevy::math::{Vec2, Vec3};

use super::brace::Brace;
use super::curve::tune::{FLOOR_CLEAR, ROOF_CLEAR};
use super::frame::Kind;
use super::rest::{Place, carry};
use crate::life::body::Body;

/// Returns how many metres behind the middle of `body` its hindmost hips lie in the rest frame `rest`,
/// 0 for a body with no legs.
pub fn aft(rest: &[Place], body: &Body) -> f32 {
    body.legs
        .iter()
        .filter_map(|leg| leg.bones.first())
        .filter_map(|&bone| rest.get(usize::from(bone)))
        .map(|hip| hip.0.z)
        .fold(0.0, f32::max)
}

/// Returns how far the torso of `body` reaches under and over the ground `ground`, a point on it and
/// its turn, when the body hangs from `root`: the heights of its lowest and highest corner.
fn span(root: Place, body: &Body, ground: Place) -> (f32, f32) {
    let Some(torso) = body.parts.first() else {
        return (0.0, 0.0);
    };
    let (at, turn) = carry(root, (torso.socket, torso.rest));
    let up = ground.1 * Vec3::Y;
    let half = 0.5 * torso.size;
    let across = |axis: Vec3| (turn * axis).dot(up).abs();
    let spread = half.x * across(Vec3::X) + half.y * across(Vec3::Y) + half.z * across(Vec3::Z);
    let over = (at - ground.0).dot(up);
    (over - spread, over + spread)
}

/// Returns the root `braced` moved along the up of `ground` so the torso of `body` stays
/// [`FLOOR_CLEAR`] hip heights over it and [`ROOF_CLEAR`] under a roof `room` metres over it, unless
/// it already stood nearer at ease, hanging from `free`. The floor wins over the roof.
pub fn kept(
    braced: Place,
    (free, ground): (Place, Place),
    (body, room): (&Body, Option<f32>),
) -> Place {
    let height = body.height.max(0.05);
    let (low, high) = span(braced, body, ground);
    let (rest_low, rest_high) = span(free, body, ground);
    let floor = rest_low.min(FLOOR_CLEAR[0] * height);
    let roof = room.map_or(f32::INFINITY, |r| (r - ROOF_CLEAR * height).max(rest_high));
    let up = ground.1 * Vec3::Y;
    let by = match low < floor {
        true => floor - low,
        false => -(high - roof).max(0.0).min(low - floor),
    };
    (braced.0 + up * by, braced.1)
}

/// Moves the joints after the first of `points`, the rest joints of a chain of `kind` braced as
/// `brace` on a body of hip height `height`, over the floor `ground` under each and under its roof.
/// A body at ease, or a chain that is not a neck or a tail, is left as it is.
pub fn chain(
    points: &mut [Vec3],
    (kind, brace): (Kind, &Brace),
    ground: &dyn Fn(Vec2) -> f32,
    height: f32,
) {
    if brace.at_ease() || !matches!(kind, Kind::Neck | Kind::Tail) {
        return;
    }
    let last = points.len().saturating_sub(1);
    for (i, p) in points.iter_mut().enumerate().skip(1) {
        let tip = kind == Kind::Neck && i == last;
        let clear = FLOOR_CLEAR[usize::from(tip)] * height;
        let floor = ground(Vec2::new(p.x, p.z));
        let roof = brace
            .room
            .map_or(f32::INFINITY, |r| floor + r - ROOF_CLEAR * height);
        p.y = p.y.min(roof).max(floor + clear);
    }
}
