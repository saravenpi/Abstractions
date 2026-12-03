//! Tests of the habitat as a shelter: no animal notices a robot inside it, however near and loud, and a
//! hunter that went for a robot stops attacking once the robot is inside, and is calm a few seconds later,
//! as when a robot gets away.

use bevy::math::{DVec3, Vec2, Vec3};

use super::Stance;
use super::feel::{Air, Threat, perceive};
use super::meter::Meter;
use super::stance::{Foe, Me, choose};
use super::tests::{fill, grazer, robot};
use crate::life::Guild;

/// Seconds after the robot went indoors within which the hunter is calm.
const CALM_WITHIN: f32 = 8.0;

/// Returns `threat` inside the habitat.
fn indoors(threat: Threat) -> Threat {
    Threat {
        sheltered: true,
        ..threat
    }
}

/// Returns the stance of a hungry hunter of 200 kg that is most aware of a robot by `best`, as the
/// judgment weighs it.
fn stance(best: Option<(usize, f32)>) -> Stance {
    let me = Me {
        mass: 200.0,
        health: 1.0,
        guild: Guild::Hunter,
        hungry: true,
        cornered: false,
        guarding: false,
        grace: false,
        provoked: false,
        boss: false,
    };
    let foe = Foe {
        mass: 80.0,
        robot: true,
    };
    best.map_or(Stance::Calm, |(_, aware)| choose(aware, &me, &foe))
}

/// A loud robot running 2 m from an animal is never noticed while it stands inside the habitat.
#[test]
fn a_robot_indoors_is_never_noticed() {
    let me = grazer(1.0);
    let flat = |_: Vec2| 0.0;
    let near = robot(&me, Vec3::new(2.0, 0.0, 0.0), (6.0, 3.0));
    assert!(fill(&me, near, &flat, DVec3::ZERO).is_some());
    assert_eq!(fill(&me, indoors(near), &flat, DVec3::ZERO), None);
}

/// A hunter goes for a robot 5 m off within two seconds. Once the robot goes indoors 5 m off, the hunter
/// stops attacking and is calm within [`CALM_WITHIN`] seconds, and stays calm for the next 20 seconds.
#[test]
fn a_hunter_gives_up_a_robot_that_went_indoors() {
    let me = grazer(1.0);
    let flat = |_: Vec2| 0.0;
    let air = Air {
        wind: DVec3::ZERO,
        ground: &flat,
        dt: 0.1,
    };
    let outside = robot(&me, Vec3::new(5.0, 0.0, 0.0), (1.5, 1.0));
    let mut meter = Meter::default();
    let mut step = |threat: Threat| stance(perceive(&mut meter, &me, &[threat], &air));
    let hunted = (0..20).map(|_| step(outside)).last();
    assert_eq!(hunted, Some(Stance::Attack));
    let calm = (1..=300).find(|_| step(indoors(outside)) == Stance::Calm);
    let seconds = calm.map_or(f32::INFINITY, |frames| frames as f32 * air.dt);
    assert!(
        seconds <= CALM_WITHIN,
        "the hunter was calm only after {seconds} s"
    );
    assert!((0..200).all(|_| step(indoors(outside)) == Stance::Calm));
}
