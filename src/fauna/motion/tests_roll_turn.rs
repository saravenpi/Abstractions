//! Rollers turn by the distance they go: the angle over every whole turn is the distance over the
//! radius, the axle rides at the radius, and a rig set anew keeps the angle it showed.

use std::f32::consts::TAU;

use bevy::math::{Vec2, Vec3};

use super::fixtures_soft::ball;
use super::rig::Motion;
use super::root::{anew, wrap};
use super::tests_plans::drive;
use super::tests_roll::{FRAMES, SINK, rollers};
use crate::life::body::Body;

/// Rolls `body` straight ahead at 1.5 m/s over flat ground, checks that its axle rides no lower than
/// its lowest and no higher than its highest height, and returns the radians it turned and the metres
/// it went ahead at the end of its last whole turn, and the mean radius of its wheel. A body that first
/// tips back onto a face goes back as it turns back, so both count signed.
fn whole_turns(body: &Body) -> (f32, f32, f32) {
    let flat = |_: Vec2| 0.0;
    let mut motion = Motion::new(body, Vec3::ZERO, Vec3::NEG_Z, 5);
    let (mut turned, mut went, mut whole) = (0.0, 0.0, (0.0, 0.0));
    for _ in 0..FRAMES {
        let (roll, at) = (motion.beat.roll, motion.root.at);
        motion.step(body, &drive(Vec3::NEG_Z * 1.5, 0.0), &flat, 1.0 / 30.0);
        let before = (turned / TAU).floor();
        turned += wrap(motion.beat.roll - roll);
        went += (motion.root.at - at).dot(Vec3::NEG_Z);
        if (turned / TAU).floor() > before {
            whole = (turned, went);
        }
        let wheel = motion.wheel.expect("a roller has a wheel");
        let axle = (motion.root.place + motion.root.turn * wheel.hub).y;
        let least = wheel.heights.iter().copied().fold(f32::MAX, f32::min);
        assert!(
            axle > least - SINK && axle < wheel.reach + SINK,
            "axle {axle} m high out of {least} to {} m",
            wheel.reach
        );
    }
    (whole.0, whole.1, motion.wheel.map_or(0.0, |w| w.radius))
}

/// Every grown roller and a plain ball turn by the distance they go over their radius, within 5
/// percent over their whole turns.
#[test]
fn rollers_turn_by_the_distance_over_their_radius() {
    let mut bodies: Vec<Body> = rollers().into_iter().map(|g| g.body).collect();
    bodies.push(ball());
    for body in &bodies {
        let (turned, went, radius) = whole_turns(body);
        assert!(turned >= TAU, "never turned a whole turn: {turned} rad");
        let ratio = turned * radius / went;
        assert!(
            (ratio - 1.0).abs() < 0.05,
            "turned {turned} rad over {went} m on a radius of {radius} m"
        );
    }
}

/// A plain ball rides with its axle within a tenth of its radius of the radius all along its roll,
/// and a rig set anew keeps the angle the ball had rolled to.
#[test]
fn a_ball_rolls_at_its_radius_and_keeps_its_angle_anew() {
    let body = ball();
    let flat = |_: Vec2| 0.0;
    let mut motion = Motion::new(&body, Vec3::ZERO, Vec3::NEG_Z, 5);
    for _ in 0..FRAMES {
        motion.step(&body, &drive(Vec3::NEG_Z * 1.5, 0.0), &flat, 1.0 / 30.0);
        let wheel = motion.wheel.expect("a ball has a wheel");
        let axle = (motion.root.place + motion.root.turn * wheel.hub).y;
        assert!(
            (axle - wheel.radius).abs() < 0.1 * wheel.radius,
            "axle {axle} m high on a radius of {} m",
            wheel.radius
        );
    }
    let at = motion.root.at + Vec3::X;
    let mut moved = anew(&motion, &body, (at, Vec3::NEG_Z), 5);
    assert_eq!(moved.beat.roll.to_bits(), motion.beat.roll.to_bits());
    moved.step(&body, &drive(Vec3::ZERO, 0.0), &flat, 1.0 / 30.0);
    let jump = wrap(moved.beat.roll - motion.beat.roll).abs();
    assert!(
        jump < 0.3,
        "the angle jumped {jump} rad when the rig was set anew"
    );
}
