//! Steering math of the autopilot: the stick that turns the nose onto a course, and the way
//! around a body that stands in it.

use bevy::math::{DQuat, DVec3};

mod tangent;

use super::body::Ship;
use super::warp::SPOOL_TIME;
use super::wells::Well;
pub(in crate::ship) use tangent::DETECT_BERTH;
use tangent::{MAX_REFINES, corner, nearest_blocker};

/// Stick deflection per radian between the nose and the course.
const AIM_GAIN: f64 = 2.0;

/// Returns the stick of pitch, yaw and roll that turns the nose of a ship with orientation `rot`
/// toward the unit direction `course`. With the flight assist the stick is a turn rate, so the
/// nose settles on the course.
pub fn aim(rot: DQuat, course: DVec3) -> DVec3 {
    let seen = rot.inverse() * course;
    let axis = DVec3::NEG_Z.cross(seen);
    let angle = axis.length().atan2(-seen.z);
    let turn = axis.try_normalize().unwrap_or(DVec3::X);
    turn * (angle * AIM_GAIN).min(1.0)
}

/// Returns a tangent-corner waypoint from `from` to `to` clearing every well in `wells` except
/// `skip`, or nothing when the straight segment from `from` to `to` is clear.
pub fn waypoint(wells: &[Well], from: DVec3, to: DVec3, skip: Option<usize>) -> Option<DVec3> {
    let mut goal = to;
    for step in 0..MAX_REFINES {
        let Some(idx) = nearest_blocker(wells, from, goal, skip) else {
            return (step > 0).then_some(goal);
        };
        let pos = corner(&wells[idx], from, goal, 1.0)?;
        if nearest_blocker(wells, from, pos, skip).is_none() {
            return Some(pos);
        }
        let neg = corner(&wells[idx], from, goal, -1.0)?;
        if nearest_blocker(wells, from, neg, skip).is_none() {
            return Some(neg);
        }
        goal = pos;
    }
    Some(goal)
}

/// Plans the next detour waypoint and unit steering direction from `ship` along `to`, projecting
/// both the ship and `wells` forward by [`SPOOL_TIME`] while the drive is off.
pub fn plot(wells: &[Well], ship: &Ship, to: DVec3, skip: Option<usize>) -> (Option<DVec3>, DVec3) {
    let direct = to.try_normalize().unwrap_or_else(|| ship.forward());
    let from = ship.pos + ship.vel * SPOOL_TIME;
    let drifted: Vec<Well> = wells
        .iter()
        .map(|well| Well {
            pos: well.pos + well.vel * SPOOL_TIME,
            ..*well
        })
        .collect();
    let way = waypoint(&drifted, from, from + to, skip);
    match way.and_then(|at| (at - from).try_normalize().map(|dir| (at, dir))) {
        Some((at, dir)) => (Some(at), dir),
        None => (None, direct),
    }
}
