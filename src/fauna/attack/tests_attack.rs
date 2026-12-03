//! Tests of the beat of an attack, the fall of a body that died and the attacks bodies have.

use bevy::math::Vec3;

use super::force::joules;
use super::kinds::Kind;
use super::limbs::Broken;
use super::span::Drawn;
use super::timing::{Attacking, wind};
use super::tune::STRIKE;
use crate::fauna::motion::Motion;
use crate::fauna::motion::dead::{Fall, lain};
use crate::fauna::rig::planet;
use crate::life::body::frames;

/// The wind-up grows with the body: 0.68 s for a metre under 22 m/s², 1.1 s for four.
#[test]
fn the_wind_up_grows_with_size() {
    assert!((wind(1.0, 22.0) - 0.676).abs() < 0.01);
    assert!((wind(4.0, 22.0) - 1.1).abs() < 0.03);
    assert!(wind(0.1, 22.0) < wind(1.0, 22.0));
    assert!(wind(1.0, 5.0) > wind(1.0, 22.0));
}

/// An attack is drawn back through its wind-up, thrown out in its blow and eased back to rest.
#[test]
fn the_swing_goes_back_then_out_then_home() {
    let mut a = Attacking::begin(Kind::Bite, 1.0, 22.0);
    assert_eq!(a.swing(), 0.0);
    a.t = a.wind;
    assert!((a.swing() + 1.0).abs() < 1e-4);
    a.t = a.wind + 0.5 * STRIKE;
    assert!(a.striking() && a.swing().abs() < 1e-3);
    a.t = a.wind + STRIKE;
    assert!((a.swing() - 1.0).abs() < 1e-3 && !a.striking());
    a.t += 1.5 * a.wind;
    assert!(a.over() && a.swing() < 1e-3);
}

/// Every body of the home planet that died where it stood lies still within a few seconds, in the pose
/// its carcass key gives, the pose a carcass drawn again lies in.
#[test]
fn a_body_that_died_falls_and_lies_still() {
    let (_, _, life) = planet(true);
    let life = life.expect("the home planet lives");
    for (n, species) in life.species.iter().enumerate() {
        let body = &species.body;
        let start = Motion::new(body, Vec3::ZERO, Vec3::NEG_Z, n as u64).pose(body);
        let fall = Fall::new(body, 7, &start, 9.8);
        assert!(
            !fall.done(0.0) && fall.done(6.0),
            "{}: never lies still",
            species.name
        );
        let mut pose = Vec::new();
        fall.pose(6.0, &mut pose);
        assert_eq!(pose, lain(body, 7), "{}: lies another way", species.name);
    }
}

/// A charge or a trample carries more energy than a bite of the same body.
#[test]
fn a_dash_hits_harder_than_a_bite() {
    assert!(joules(Kind::Charge, 200.0, 8.0) > joules(Kind::Bite, 200.0, 8.0));
    assert!(joules(Kind::Trample, 600.0, 5.0) > joules(Kind::Swipe, 600.0, 5.0));
}

/// Bodies with horns charge, those with jaws bite, heavy ones trample, and nothing has an attack
/// whose parts are all broken.
#[test]
fn bodies_have_the_attacks_their_parts_give() {
    let (_, _, life) = planet(true);
    let life = life.expect("the home planet lives");
    let mut kinds = 0;
    for species in &life.species {
        for kind in Kind::ORDER {
            if kind.can(species, Broken::default()) {
                kinds += 1;
                let rest = frames(&species.body.parts);
                let drawn = Drawn {
                    body: &species.body,
                    rest: &rest,
                };
                assert!(kind.reach(&drawn) > 0.0);
            }
        }
        let every = Broken(u64::MAX);
        assert!(!Kind::Charge.can(species, every) && !Kind::Sweep.can(species, every));
        assert!(!Kind::Bite.can(species, every));
    }
    assert!(kinds > 0);
}
