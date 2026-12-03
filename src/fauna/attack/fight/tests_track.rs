//! Tests of the tracking of a wind-up: a planted body pivots toward the robot until its move commits,
//! a quick bite late and a slam early, keeps its planted feet where they are while it pivots on a
//! slope and on the tilted floor of a cave, and turns to a robot that stands behind it.

use bevy::math::{Vec2, Vec3};

use super::super::timing::wind;
use super::brain::{Class, late};
use super::tune::DIALS;
use crate::fauna::cave::{CaveBound, floor_or};
use crate::fauna::motion::root::{wrap, yaw_of};
use crate::fauna::motion::{Detail, Drive, Motion};
use crate::fauna::rig::planet;
use crate::life::body::{Body, Locomotion};

/// Seconds of one frame.
const DT: f32 = 1.0 / 30.0;

/// Gravity of the tests, metres per second squared.
const GRAVITY: f32 = 9.81;

/// Most metres a planted foot may move while the body pivots.
const PLANTED: f32 = 0.02;

/// Returns the bodies of the first walkers of the home planet.
fn walkers() -> Vec<Body> {
    let (_, _, life) = planet(true);
    let life = life.expect("the home planet lives");
    let walks = |b: &Body| b.locomotion == Locomotion::Walk && !b.legs.is_empty();
    let bodies: Vec<Body> = life
        .species
        .into_iter()
        .map(|s| s.body)
        .filter(walks)
        .take(4)
        .collect();
    assert!(!bodies.is_empty(), "no walker on the home planet");
    bodies
}

/// Returns an alarmed standing drive that looks at `look`.
fn stand_at(look: Vec3) -> Drive {
    Drive {
        velocity: Vec3::ZERO,
        look: Some(look),
        gravity: GRAVITY,
        excite: 1.0,
        detail: Detail::Full,
    }
}

/// Returns where the robot stands `t` seconds into a wind-up of `wind` seconds: 3 m ahead, then
/// stepping 2 m aside from half the wind-up to three quarters of it.
fn robot(t: f32, wind: f32) -> Vec3 {
    let step = ((t / wind - 0.5) / 0.25).clamp(0.0, 1.0);
    Vec3::new(2.0 * step, 0.0, -3.0)
}

/// Returns the radians `body` faces off the robot at the end of a wind-up of a move of `class` at
/// Normal, on flat ground, the robot stepping aside halfway through.
fn miss(body: &Body, class: Class) -> f32 {
    let flat = |_: Vec2| 0.0;
    let wind = wind(body.length, GRAVITY);
    let mut motion = Motion::new(body, Vec3::ZERO, Vec3::NEG_Z, 3);
    let mut first = None;
    let mut t = 0.0;
    while t < wind {
        let now = robot(t, wind);
        if late(class, (t, wind), &DIALS[1]) {
            first = first.or(Some(now));
        }
        motion.step(body, &stand_at(first.unwrap_or(now)), &flat, DT);
        t += DT;
    }
    let way = robot(wind, wind) - motion.root.at;
    wrap(yaw_of(way) - motion.root.yaw.at).abs()
}

/// A robot that steps 2 m aside halfway through the wind-up is still faced at the strike of a bite,
/// which commits late, and not at the strike of a slam, which committed before it stepped.
#[test]
fn a_sidestep_is_faced_by_a_bite_not_by_a_slam() {
    for body in walkers() {
        let bite = miss(&body, Class::Light);
        let slam = miss(&body, Class::Big);
        assert!(bite < 0.17, "a bite missed by {bite} rad");
        assert!(slam > 0.35, "a slam followed the robot to {slam} rad");
    }
}

/// Settles `body` on `ground` for a second facing a robot ahead, so its feet first set down on the
/// slope, then pivots it toward the robot as it circles a quarter turn each second, and returns the
/// most metres a foot planted over two frames moved while it pivots.
fn slid(body: &Body, ground: &dyn Fn(Vec2) -> f32) -> f32 {
    let mut motion = Motion::new(body, Vec3::Y * ground(Vec2::ZERO), Vec3::NEG_Z, 5);
    let mut most = 0.0_f32;
    for k in -30..90 {
        let angle = k.max(0) as f32 * DT * std::f32::consts::FRAC_PI_2;
        let at = Vec2::new(angle.sin(), -angle.cos()) * 4.0;
        let look = Vec3::new(at.x, ground(at), at.y);
        let before = motion.feet.clone();
        motion.step(body, &stand_at(look), &|p| ground(p), DT);
        for (was, foot) in before.iter().zip(&motion.feet).filter(|_| k > 0) {
            if was.planted && foot.planted {
                most = most.max(was.at.distance(foot.at));
            }
        }
    }
    most
}

/// On a 25 degree plane and on the tilted floor of a cave, no planted foot slides more than 2 cm
/// while the body pivots after the robot.
#[test]
fn a_pivot_keeps_the_feet_planted() {
    let grade = 25.0_f32.to_radians().tan();
    let plane = move |p: Vec2| grade * p.x;
    let cave = CaveBound {
        floor_y: -20.0,
        tilt: Vec2::new(0.15, 0.0),
        center: Vec2::ZERO,
        radius: 12.0,
        height: 10.0,
    };
    let chamber = |p: Vec2| floor_or(Some(&cave), p, |_| 0.0);
    for body in walkers() {
        let on_plane = slid(&body, &plane);
        let in_cave = slid(&body, &chamber);
        assert!(on_plane <= PLANTED, "a foot slid {on_plane} m on the plane");
        assert!(in_cave <= PLANTED, "a foot slid {in_cave} m in the cave");
    }
}

/// A body that faces away from a robot standing 3 m behind it turns to face it within two seconds.
#[test]
fn a_robot_behind_is_turned_to() {
    let flat = |_: Vec2| 0.0;
    let behind = Vec3::new(0.0, 0.0, 3.0);
    for body in walkers() {
        let mut motion = Motion::new(&body, Vec3::ZERO, Vec3::NEG_Z, 9);
        for _ in 0..60 {
            motion.step(&body, &stand_at(behind), &flat, DT);
        }
        let off = wrap(yaw_of(behind - motion.root.at) - motion.root.yaw.at).abs();
        assert!(off < 0.2, "still {off} rad off the robot behind");
    }
}
