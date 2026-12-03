//! Tests of where a glob of spit meets something: a pillar in its way stops it before its ground, a
//! cave wall stops it, in a cave it lands on the tilted floor of the chamber and not on the hill over
//! it, a slope gives its own normal, and the splash leaves the surface it met.

use bevy::math::{Vec2, Vec3};

use super::floor::plane;
use super::meet::{Met, on_ground, on_solid, rebound};
use crate::fauna::attack::boss_arc::{STEP, fly};
use crate::fauna::attack::tune::GLOB_LIFE;
use crate::fauna::cave::{CaveBound, floor_or};

/// Gravity in metres per second squared and no drag: the arcs of these tests.
const AIR: (f32, f32) = (9.81, 0.0);

/// Radius in metres of the glob of these tests.
const RADIUS: f32 = 0.2;

/// Returns where a glob thrown from `from` with velocity `vel` first meets what `meets` finds on a step
/// of its flight from one place to the next, flying in whole steps as the game flies it, for
/// [`GLOB_LIFE`] seconds at most.
fn landing(from: Vec3, vel: Vec3, meets: &dyn Fn(Vec3, Vec3) -> Option<Met>) -> Option<Met> {
    let (mut at, mut vel) = (from, vel);
    for _ in 0..(GLOB_LIFE / STEP) as usize {
        let was = at;
        (at, vel) = fly(at, vel, AIR, STEP);
        if let Some(met) = meets(was, at) {
            return Some(met);
        }
    }
    None
}

/// Returns where a glob thrown from `from` at `vel` first meets the solid `wall`, if any, or `ground`.
fn lands(from: Vec3, vel: Vec3, wall: Option<(Vec3, Vec3)>, ground: &dyn Fn(Vec2) -> f32) -> Met {
    let meets = |was: Vec3, now: Vec3| {
        let solid = wall.and_then(|plane| on_solid((was, now), RADIUS, plane));
        solid.or_else(|| on_ground((was, now), RADIUS, ground))
    };
    landing(from, vel, &meets).expect("it lands")
}

/// A glob thrown flat over level ground at a pillar ten metres off splashes on the face of the pillar,
/// facing back at it, high over the ground; with the pillar gone it flies on and lands on the ground.
#[test]
fn a_pillar_in_its_way_stops_a_glob_before_its_ground() {
    let level = |_: Vec2| 0.0;
    let (from, vel) = (Vec3::new(0.0, 3.0, 0.0), Vec3::new(20.0, 2.0, 0.0));
    let face = (Vec3::new(10.0, 0.0, 0.0), Vec3::NEG_X);
    let met = lands(from, vel, Some(face), &level);
    assert!((met.at.x - 10.0).abs() < 1e-3, "{met:?}");
    assert!(met.at.y > 1.0 && met.normal == Vec3::NEG_X, "{met:?}");
    let open = lands(from, vel, None, &level);
    assert!(
        open.at.x > 10.0 && open.at.y.abs() < 1e-3 && open.normal == Vec3::Y,
        "{open:?}"
    );
}

/// A glob that flies along a wall or away from it is not stopped by it.
#[test]
fn a_glob_passing_a_wall_is_not_stopped() {
    let face = (Vec3::new(10.0, 0.0, 0.0), Vec3::NEG_X);
    let along = on_solid(
        (Vec3::new(5.0, 2.0, 0.0), Vec3::new(5.0, 2.0, 3.0)),
        RADIUS,
        face,
    );
    let behind = on_solid(
        (Vec3::new(12.0, 2.0, 0.0), Vec3::new(13.0, 2.0, 0.0)),
        RADIUS,
        face,
    );
    assert!(along.is_none() && behind.is_none());
}

/// In a cave thirty metres down, a glob spat across the chamber lands on its tilted floor, under the
/// hill over the cave, facing up the tilt of the floor; spat at the wall of the chamber it splashes on
/// the wall.
#[test]
fn in_a_cave_a_glob_lands_on_the_chamber_floor_or_its_wall() {
    let cave = CaveBound {
        floor_y: -30.0,
        tilt: Vec2::new(0.15, 0.05),
        center: Vec2::ZERO,
        radius: 20.0,
        height: 12.0,
    };
    let hill = |at: Vec2| 2.0 + 0.1 * at.x;
    let floor = |at: Vec2| floor_or(Some(&cave), at, hill);
    let from = Vec3::new(0.0, cave.floor(Vec2::ZERO) + 2.5, 0.0);
    let met = lands(from, Vec3::new(8.0, 3.0, 2.0), None, &floor);
    let at = Vec2::new(met.at.x, met.at.z);
    assert!((met.at.y - cave.floor(at)).abs() < 1e-3, "{met:?}");
    assert!(met.normal.distance(plane(&cave).1) < 1e-3, "{met:?}");
    let wall = (
        Vec3::new(6.0, 0.0, 0.0),
        Vec3::new(-1.0, 0.0, 0.2).normalize(),
    );
    let struck = lands(from, Vec3::new(14.0, 1.0, 0.0), Some(wall), &floor);
    assert!(
        (struck.at - wall.0).dot(wall.1).abs() < 1e-3 && struck.normal == wall.1,
        "{struck:?}"
    );
    assert!(
        struck.at.y > cave.floor(Vec2::new(struck.at.x, struck.at.z)),
        "{struck:?}"
    );
}

/// On a 25 degree slope the glob meets the ground with the normal of the slope, not straight up.
#[test]
fn a_glob_landing_on_a_slope_meets_its_normal() {
    let tilt = 25.0_f32.to_radians();
    let slope = |at: Vec2| -at.x * tilt.tan();
    let met = lands(
        Vec3::new(0.0, 4.0, 0.0),
        Vec3::new(6.0, 1.0, 0.0),
        None,
        &slope,
    );
    let want = Vec3::new(tilt.sin(), tilt.cos(), 0.0);
    assert!(met.normal.distance(want) < 1e-3, "{met:?}");
}

/// The spit of a splash leaves the surface it met along the flight mirrored off it, slower, and never
/// into it: off the ground it keeps its way along it and goes up, off a wall it comes back.
#[test]
fn the_splash_leaves_the_surface_it_met() {
    let vel = Vec3::new(12.0, -6.0, 3.0);
    let off_ground = rebound(vel, Vec3::Y);
    assert!(off_ground.y > 0.0 && off_ground.x > 0.0 && off_ground.length() < vel.length());
    let off_wall = rebound(Vec3::new(12.0, 1.0, 0.0), Vec3::NEG_X);
    assert!(off_wall.x < 0.0 && off_wall.y > 0.0);
    for normal in [Vec3::Y, Vec3::NEG_X, Vec3::new(0.3, 0.9, 0.1).normalize()] {
        assert!(
            rebound(vel, normal).dot(normal) >= 0.0,
            "into the surface of {normal}"
        );
    }
}
