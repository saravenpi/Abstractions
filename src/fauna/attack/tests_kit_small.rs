//! Tests of the kit of every animal that fights: a leap lands where a running robot goes, a light blow
//! backs off once it landed and a heavy one stands, a trip and a leap lay the robot down, and the low
//! and the reaching moves ask for different answers.

use bevy::math::Vec3;
use bevy::prelude::Entity;

use super::fight::moves::Move;
use super::fight::moves::rig::{beast, zoo};
use super::foe::Foe;
use super::kit::{Answer, Then};
use super::land::landing;
use super::rig::G;
use super::timing::Attacking;
use crate::avatar::hurt::tune::FALL_AT;
use crate::fauna::senses::tune::ROBOT_KG;

/// Returns the move `mv` just begun by a 1 m body.
fn begun(mv: Move) -> Attacking {
    Attacking::of(mv, (1.0, false), (G, 1.0))
}

/// A robot seen running at 3 m/s for 6 s is led by a leap by the way it runs, by the time the leap
/// takes to land; a still robot is aimed at where it stands.
#[test]
fn a_leap_lands_where_a_running_robot_goes() {
    let mut leap = begun(Move::Leap);
    let still = leap.led(Vec3::ONE);
    assert_eq!(still, Vec3::ONE, "a still robot");
    for i in 0..=120 {
        leap.watch(Vec3::X * 3.0 * 0.05 * i as f32, 0.05);
    }
    let at = Vec3::X * 18.0;
    let ahead = leap.led(at);
    assert!((leap.drift.x - 3.0).abs() < 0.05, "{:?}", leap.drift);
    let flight = leap.thrown() + leap.active;
    assert!(
        (ahead - at - leap.drift * flight).length() < 1e-4,
        "{ahead:?}"
    );
    assert!(ahead.x > at.x + 2.0 * flight, "ahead of the robot");
}

/// A bite backs off once its blow landed and its strike is over, not before and not when it missed;
/// a trample stands where it struck.
#[test]
fn a_light_blow_hits_and_backs_off() {
    let mut bite = begun(Move::Bite);
    bite.t = bite.thrown() + bite.active + 0.01;
    assert!(!bite.backs(), "it missed");
    bite.struck = true;
    assert!(bite.backs(), "it landed");
    bite.t = 0.5 * bite.thrown();
    assert!(!bite.backs(), "still winding up");
    let mut trample = begun(Move::Trample);
    trample.struck = true;
    trample.t = trample.thrown() + trample.active + 0.01;
    assert!(!trample.backs(), "a trample stands");
}

/// A sweep of the tail and a leap of a 150 kg hunter push the robot past the push that knocks it down,
/// however light the blow; a jump answers the sweep, a step back the leap.
#[test]
fn a_trip_and_a_leap_lay_the_robot_down() {
    let found = zoo().into_iter().find(|(n, _)| *n == "quadruped");
    let hunter = beast(found.expect("a hunter").1);
    let foe = Foe {
        local: Vec3::new(0.0, 0.9, -1.0),
        render: Vec3::new(0.0, 0.9, -1.0),
        up: Vec3::Y,
        look: Vec3::Z,
        away: Vec3::NEG_Z,
    };
    for mv in [Move::Sweep, Move::Spin, Move::Leap] {
        assert_eq!(mv.gauge().then, Then::Fell, "{mv:?}");
        let blow = landing(Entity::PLACEHOLDER, &begun(mv), &hunter, &foe, G);
        assert!(
            blow.momentum > FALL_AT * ROBOT_KG,
            "{mv:?}: {}",
            blow.momentum
        );
    }
    assert_eq!(Move::Sweep.gauge().answer, Answer::Jump);
    assert_eq!(Move::Leap.gauge().answer, Answer::Backstep);
}

/// The low moves are answered by a jump and nothing the jaws or the claws make is: a hunter that
/// trips and bites cannot be beaten by jumping alone, nor by stepping back alone.
#[test]
fn the_low_and_the_reaching_moves_ask_for_different_answers() {
    let low = [Move::Sweep, Move::Spin];
    let reach = [Move::Bite, Move::Snap, Move::Swipe, Move::Rake, Move::Leap];
    assert!(low.iter().all(|mv| mv.gauge().answer == Answer::Jump));
    assert!(reach.iter().all(|mv| mv.gauge().answer == Answer::Backstep));
    let light = [Move::Bite, Move::Snap, Move::Swipe, Move::Rake];
    assert!(light.iter().all(|mv| mv.gauge().then == Then::Retreat));
}
