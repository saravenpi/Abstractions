//! Pure collision math for creatures against solids and robots. A body is a capsule along its heading
//! that runs from its drawn rump to its drawn nose, so nothing is held off from where the mesh shows
//! nothing.

use bevy::math::{DVec3, Vec2, Vec3, Vec3Swizzles};
use bevy::prelude::*;

use crate::fauna::beast::Part;
use crate::fauna::place::Spot;
use crate::life::body::{Body, Locomotion};

/// Horizontal reach around the local player within which creatures collide against static solids.
pub(super) const SOLID_NEAR: f64 = 96.0;

/// Extra clearance in metres added past a collider surface after depenetration.
pub(super) const PUSH_PAD: f32 = 0.02;

/// Half the standing height of the robot capsule in metres.
pub(super) const ROBOT_HALF: f32 = 0.5 * crate::player::BODY_LENGTH + crate::player::BODY_RADIUS;

/// Mutable query of the child body-part transforms shifted with a corrected beast.
pub(in crate::fauna) type Parts<'w, 's> = Query<
    'w,
    's,
    &'static mut Transform,
    (
        With<Part>,
        Without<crate::player::Player>,
        Without<crate::avatar::Avatar>,
    ),
>;

/// Returns true when a body stands on the ground surface rather than flying or swimming.
pub(in crate::fauna) fn grounded(locomotion: Locomotion) -> bool {
    matches!(
        locomotion,
        Locomotion::Walk | Locomotion::Slither | Locomotion::Ooze | Locomotion::Tumble
    )
}

/// Removes any horizontal velocity component pointing opposite `outward`.
pub(in crate::fauna) fn strip_inward(vel: &mut Vec3, outward: Vec2) {
    let Some(dir) = outward.try_normalize() else {
        return;
    };
    let inward = vel.xz().dot(dir);
    if inward < 0.0 {
        vel.x -= dir.x * inward;
        vel.z -= dir.y * inward;
    }
}

/// Returns the horizontal depenetration shift in local XZ when a sphere of `radius` centred at
/// `probe` overlaps a collider whose nearest surface projection is `proj`.
pub(in crate::fauna) fn depenetrate_offset(
    probe: Vec3,
    proj: Vec3,
    is_inside: bool,
    radius: f32,
    fallback: Vec2,
) -> Vec2 {
    if is_inside {
        let flat = (proj - probe).xz();
        return match flat.try_normalize() {
            Some(dir) => dir * (flat.length() + radius + PUSH_PAD),
            None => fallback.normalize_or(Vec2::X) * (radius + 0.5),
        };
    }
    let outward = (probe - proj).xz();
    let dist = probe.distance(proj);
    if dist >= radius || outward.length() < 0.25 * dist {
        return Vec2::ZERO;
    }
    let dir = outward
        .try_normalize()
        .unwrap_or_else(|| fallback.normalize_or(Vec2::X));
    dir * ((radius - dist) + PUSH_PAD)
}

/// Returns true when a robot whose middle is `up` metres over the root of `body`, a capsule of
/// `radius`, is level with it: the two overlap in height, the robot does not fit cleanly beneath a
/// tall torso underside, and its soles are not over the axis of the torso of a walker, where it
/// stands on its back and rides it instead of pushing it away.
fn level(body: &Body, radius: f32, up: f32) -> bool {
    let on_ground = grounded(body.locomotion);
    let (low, high) = if on_ground {
        (0.0, (body.height + radius).max(0.5))
    } else {
        (-radius, radius)
    };
    let under = on_ground && body.length >= 4.5 && up + ROBOT_HALF < 0.55 * body.height;
    let atop = on_ground && up - ROBOT_HALF > body.height;
    up - ROBOT_HALF < high && low < up + ROBOT_HALF && !under && !atop
}

/// Returns the local XZ push away from a standing robot at planet position `robot_planet` by
/// projecting onto the axis of the creature's capsule along `facing`, skipping horizontal torso
/// push when the robot fits cleanly beneath a tall torso underside. `spine` gives the metres ahead of
/// and behind the root of the two ends of that axis and its radius: the drawn body from rump to nose.
/// A robot right on the axis is let out by the nearer end.
pub(in crate::fauna) fn push_from_robot(
    spot: &Spot,
    (at, facing): (Vec3, Vec2),
    (body, spine): (&Body, (f32, f32, f32)),
    robot_planet: DVec3,
) -> Option<Vec2> {
    let robot = spot.local(robot_planet);
    let (front, back, radius) = spine;
    if !level(body, radius, robot.y - at.y) {
        return None;
    }
    let fwd = facing.normalize_or(Vec2::X);
    let proj = (robot - at).xz().dot(fwd).clamp(-back, front);
    let closest = at.xz() + fwd * proj;
    let diff = closest - robot.xz();
    let dist = diff.length();
    let min_dist = radius + crate::player::BODY_RADIUS;
    if dist >= min_dist {
        return None;
    }
    if dist > 1e-4 {
        return Some((diff / dist) * (min_dist - dist));
    }
    let (ahead, behind) = (front - proj, proj + back);
    let slide = if ahead <= behind {
        -(ahead + min_dist)
    } else {
        behind + min_dist
    };
    Some(fwd * slide)
}
