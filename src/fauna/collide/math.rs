//! Pure collision math for creatures against solids, robots and each other. A body is a capsule
//! along its heading that runs from its drawn rump to its drawn nose, so nothing is held off from
//! where the mesh shows nothing.

use bevy::math::{DVec3, Vec2, Vec3, Vec3Swizzles};
use bevy::prelude::*;

use crate::fauna::attack::{Drawn, nearest};
use crate::fauna::beast::{Beast, Part};
use crate::fauna::place::Spot;
use crate::life::Species;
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

/// Snapshot of one living drawn creature for pairwise and player separation passes.
#[derive(Clone, Copy)]
pub(in crate::fauna) struct Actor {
    /// Entity of the living beast.
    pub(in crate::fauna) entity: Entity,
    /// Index of its species in the planet life list.
    pub(in crate::fauna) species: usize,
    /// Horizontal offset accumulated from pairwise and robot pushes in local XZ.
    pub(in crate::fauna) shift: Vec2,
    /// Root position in planet axes.
    pub(in crate::fauna) pos: DVec3,
    /// Front end of the axis of its capsule in planet axes, behind its drawn nose by its radius.
    pub(in crate::fauna) nose: DVec3,
    /// Back end of the axis of its capsule in planet axes, ahead of its drawn rump by its radius.
    pub(in crate::fauna) tail: DVec3,
    /// Radius of its capsule in metres.
    pub(in crate::fauna) rad: f32,
    /// Minimum radial distance from the planet centre in metres.
    pub(in crate::fauna) r_min: f64,
    /// Maximum radial distance from the planet centre in metres.
    pub(in crate::fauna) r_max: f64,
    /// Body mass in kilograms, clamped to at least 1 kg.
    pub(in crate::fauna) mass: f32,
    /// Tangent frame the beast steps in.
    pub(in crate::fauna) spot: Spot,
}

/// Returns true when a body stands on the ground surface rather than flying or swimming.
pub(in crate::fauna) fn grounded(locomotion: Locomotion) -> bool {
    matches!(
        locomotion,
        Locomotion::Walk | Locomotion::Slither | Locomotion::Ooze | Locomotion::Tumble
    )
}

impl Actor {
    /// Returns the snapshot of the living `beast`, an animal of species `index` that is `spec`: its
    /// capsule runs along its heading from its drawn rump to its drawn nose, as tall as its body
    /// when it goes on the ground and as thick as itself when it does not.
    pub(in crate::fauna) fn of(
        entity: Entity,
        beast: &Beast,
        (index, spec): (usize, &Species),
    ) -> Self {
        let pos = beast.spot.planet(beast.motion.root.at);
        let (front, back, rad) = Drawn::of(beast, spec).spine();
        let ahead = beast.spot.rot * (beast.motion.root.turn * Vec3::NEG_Z).as_dvec3();
        let (r, tall) = (pos.length(), (spec.body.height + rad).max(0.5));
        let (below, above) = if grounded(spec.body.locomotion) {
            (0.0, tall)
        } else {
            (rad, rad)
        };
        Self {
            entity,
            species: index,
            shift: Vec2::ZERO,
            pos,
            nose: pos + ahead * f64::from(front),
            tail: pos - ahead * f64::from(back),
            rad,
            r_min: r - f64::from(below),
            r_max: r + f64::from(above),
            mass: spec.history.mass.max(1.0),
            spot: beast.spot,
        }
    }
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

/// Returns the way from `b` to `a` along the ground under the unit `up`, and the metres between the
/// nearest points of the axes of their capsules there. Two bodies whose axes cross part along the
/// line of their roots.
fn between(a: &Actor, b: &Actor, up: DVec3) -> (DVec3, f64) {
    let rel = |p: DVec3| (p - a.pos).as_vec3();
    let (on_a, on_b) = nearest((rel(a.nose), rel(a.tail)), (rel(b.nose), rel(b.tail)));
    let level = |v: DVec3| v - up * v.dot(up);
    let flat = level((on_a - on_b).as_dvec3());
    let dist = flat.length();
    if dist > 1e-4 {
        return (flat / dist, dist);
    }
    let fallback = (a.spot.rot * DVec3::X).normalize_or(DVec3::X);
    (
        level(a.pos - b.pos).try_normalize().unwrap_or(fallback),
        dist,
    )
}

/// Returns the mass-weighted horizontal push vectors in each beast's local XZ plane when the capsules
/// of `a` and `b` overlap both horizontally and radially, or `None` when separated.
pub(in crate::fauna) fn separate_pair(a: &Actor, b: &Actor) -> Option<(Vec2, Vec2)> {
    if a.r_min >= b.r_max || b.r_min >= a.r_max {
        return None;
    }
    let up = (a.pos + b.pos).normalize_or_zero();
    let (away, dist) = between(a, b, up);
    let reach = f64::from(a.rad + b.rad);
    if dist >= reach {
        return None;
    }
    let pen = reach - dist;
    let (inv_a, inv_b) = (1.0 / f64::from(a.mass), 1.0 / f64::from(b.mass));
    let share_a = inv_a / (inv_a + inv_b);
    let world_a = away * (pen * share_a);
    let world_b = -away * (pen * (1.0 - share_a));
    let push_a = (a.spot.rot.inverse() * world_a).as_vec3().xz();
    let push_b = (b.spot.rot.inverse() * world_b).as_vec3().xz();
    Some((push_a, push_b))
}

/// Returns true when a robot whose middle is `up` metres over the root of `body`, a capsule of
/// `radius`, is level with it: the two overlap in height, and the robot does not fit cleanly beneath
/// a tall torso underside.
fn level(body: &Body, radius: f32, up: f32) -> bool {
    let on_ground = grounded(body.locomotion);
    let (low, high) = if on_ground {
        (0.0, (body.height + radius).max(0.5))
    } else {
        (-radius, radius)
    };
    let under = on_ground && body.length >= 4.5 && up + ROBOT_HALF < 0.55 * body.height;
    up - ROBOT_HALF < high && low < up + ROBOT_HALF && !under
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
