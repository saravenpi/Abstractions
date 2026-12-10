//! Steering of a follower creature toward the remote creature it copies: the goal on the planet,
//! the walk or flight toward it, a fresh rig when it strays, and the pose of its child parts.

use bevy::math::{DVec3, Vec2, Vec3, Vec3Swizzles};
use bevy::prelude::*;

use super::{LEAD_MAX, Parts, RESITE_DIST, SNAP_DIST, SyncTarget, grounded, refit};
use crate::fauna::beast::Beast;
use crate::fauna::chase::{STILL_VEL, chase};
use crate::fauna::motion::Drive;
use crate::fauna::motion::root::{anew, wrap, yaw_of};
use crate::fauna::motion::spring::Follow;
use crate::fauna::place::Spot;
use crate::fauna::steer::Pace;
use crate::fauna::tune::DRIFT;
use crate::life::Species;
use crate::life::body::Body;
use crate::space::Placed;
use crate::world::{Chunks, Solid};

/// Where a follower should be this frame, on the planet and against its rig.
struct Goal {
    /// Goal position on the planet.
    planet: DVec3,
    /// Goal velocity on the planet.
    vel: DVec3,
    /// Goal facing on the planet.
    fwd: DVec3,
    /// Goal velocity in the rig's frame.
    vel_local: Vec3,
    /// Goal facing in the rig's frame, level with the ground.
    fwd_local: Vec3,
    /// Offset from the rig to the goal, in the rig's frame.
    err: Vec3,
    /// Distance from the rig to the goal: along the ground for a walker, in space for a flyer.
    gap: f32,
    /// True when the goal lies past the drift limit of the follower's spot.
    out_of_spot: bool,
}

impl Goal {
    /// Returns the goal at `planet` for the creature `target` describes, whose rig is `beast`.
    fn new(beast: &Beast, body: &Body, target: &SyncTarget, planet: DVec3) -> Self {
        let spot = beast.spot;
        let local = spot.local(planet);
        let err = local - beast.motion.root.at;
        let gap = if grounded(body.locomotion) {
            err.xz().length()
        } else {
            err.length()
        };
        let (vel, fwd) = (target.vel.as_dvec3(), target.heading.as_dvec3());
        Self {
            planet,
            vel,
            fwd,
            vel_local: (spot.rot.inverse() * vel).as_vec3(),
            fwd_local: (spot.rot.inverse() * fwd)
                .as_vec3()
                .with_y(0.0)
                .normalize_or(Vec3::NEG_Z),
            err,
            gap,
            out_of_spot: local.xz().length() > DRIFT,
        }
    }
}

/// Resets `beast`'s motion rig cleanly at `goal_planet` when a follower is too far off target.
fn snap_follower(
    terrain: &crate::world::Terrain,
    (beast, placed): (&mut Beast, &mut Placed),
    body: &Body,
    (goal_planet, vel_planet, fwd_planet): (DVec3, DVec3, DVec3),
    respot: bool,
) {
    if respot {
        let spot = Spot::at(goal_planet.normalize(), terrain.globe().radius());
        beast.spot = spot;
        placed.pos = spot.origin;
        placed.rot = spot.rot;
    }
    let spot = beast.spot;
    let local = spot.local(goal_planet);
    let at = if grounded(body.locomotion) {
        Vec3::new(local.x, spot.ground(terrain, local.xz()), local.z)
    } else {
        local
    };
    let facing = (spot.rot.inverse() * fwd_planet)
        .as_vec3()
        .with_y(0.0)
        .normalize_or(Vec3::NEG_Z);
    let vel = (spot.rot.inverse() * vel_planet).as_vec3();
    let seed = beast.lead.key().0 ^ u64::from(beast.lead.key().1);
    beast.motion = anew(&beast.motion, body, (at, facing), seed);
    beast.motion.root.vel.at = if grounded(body.locomotion) {
        vel.with_y(0.0)
    } else {
        vel
    };
}

/// Drives a follower creature's procedural rig toward `target` and poses its child parts. A follower
/// that walked far from its frame has it laid again under it, as an owned animal does. While the
/// owner stands, the follower keeps the owner's heading and only shuffles onto its place, so a small
/// error never turns the whole body around.
pub(in crate::fauna) fn follow(
    (solid, chunks, heights): (&Solid, Option<&Chunks>, &crate::fauna::ground::Heights),
    (beast, placed): (&mut Beast, &mut Placed),
    (species, parts): (&Species, &mut Parts),
    (target, time, dt): (&SyncTarget, f64, f32),
    pace: Pace,
) {
    let lead = (time - target.time).clamp(0.0, LEAD_MAX);
    let planet = target.pos + target.vel.as_dvec3() * lead;
    beast.wits.stance = target.stance;
    beast.mood.alarm = target.excite;
    let close = beast.spot.planet(beast.motion.root.at).distance(planet) <= f64::from(SNAP_DIST);
    if close && beast.motion.root.at.xz().length() > DRIFT {
        refit(solid.terrain(), (beast, placed));
    }
    let goal = Goal::new(beast, &species.body, target, planet);
    if goal.out_of_spot || goal.gap > SNAP_DIST {
        let respot = goal.out_of_spot || goal.gap > RESITE_DIST;
        let planned = (goal.planet, goal.vel, goal.fwd);
        snap_follower(
            solid.terrain(),
            (beast, placed),
            &species.body,
            planned,
            respot,
        );
    } else {
        walk(
            (solid, chunks, heights),
            (beast, species),
            &goal,
            pace,
            (dt, target.excite),
        );
    }
    pose_parts(beast, species, parts);
}

/// Walks or flies a follower toward its goal, and turns its rig to face the owner's heading.
fn walk(
    (solid, chunks, heights): (&Solid, Option<&Chunks>, &crate::fauna::ground::Heights),
    (beast, species): (&mut Beast, &Species),
    goal: &Goal,
    pace: Pace,
    (dt, excite): (f32, f32),
) {
    let is_ground = grounded(species.body.locomotion);
    let spot = beast.spot;
    let vel_mag = if is_ground {
        goal.vel_local.xz().length()
    } else {
        goal.vel_local.length()
    };
    let desired = chase(
        goal.vel_local,
        goal.err,
        (goal.gap, vel_mag),
        (pace.top, is_ground),
    );
    let drive = Drive {
        velocity: desired,
        look: Some(beast.motion.root.at + goal.fwd_local * 4.0),
        gravity: pace.gravity,
        excite,
        detail: pace.detail,
    };
    let slant = spot.slant(solid.terrain(), beast.motion.root.at.xz());
    let drawn = |x: f32, z: f32| heights.drawn(solid, chunks, x, z);
    let ground = |p: Vec2| spot.ground_near(solid.terrain(), (&slant, p), drawn);
    let was = beast.motion.root.yaw.at;
    beast.motion.step(&species.body, &drive, &ground, dt);
    if vel_mag <= STILL_VEL {
        let next = was + wrap(yaw_of(goal.fwd_local) - was) * (1.0 - (-6.0 * dt).exp());
        beast.motion.root.yaw = Follow::new(next, 0.0);
    }
}

/// Poses the child parts of a follower from its rig.
fn pose_parts(beast: &Beast, species: &Species, parts: &mut Parts) {
    for (part, (at, turn, scale)) in beast.parts.iter().zip(beast.motion.pose(&species.body)) {
        if let Some(mut t) = part.and_then(|p| parts.get_mut(p).ok()) {
            t.set_if_neq(
                Transform::from_translation(at)
                    .with_rotation(turn)
                    .with_scale(scale),
            );
        }
    }
}
