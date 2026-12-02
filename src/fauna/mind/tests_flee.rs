//! Tests of a flight that picks its way: an animal that flees a threat with a cliff straight behind it
//! runs along the plateau instead of over the edge, and still gets away.

use bevy::math::{Vec2, Vec3};

use super::rig::{DT, Lab};
use super::tune::DROP;
use crate::fauna::react::Mood;
use crate::fauna::senses::Stance;

/// Metres along x at which the plateau of the test ends.
const EDGE: f32 = 10.0;

/// Returns the ground of a plateau that ends at [`EDGE`] on a cliff falling 5 m per metre to 40 m down.
fn cliff(p: Vec2) -> f32 {
    (-5.0 * (p.x - EDGE)).clamp(-40.0, 0.0)
}

/// Returns the mood of an animal that flees a threat standing at `threat`.
fn fleeing(threat: Vec3) -> Mood {
    Mood {
        alarm: 1.0,
        fleeing: true,
        threat,
        stance: Stance::Flee,
        ..Mood::default()
    }
}

/// An animal that flees a threat 6 m behind it, with the edge of a cliff 10 m straight ahead and the
/// plateau open to both sides, for 16 individuals with the threat a little to either side: on no frame
/// of 12 seconds does it stand lower than the step it takes down at once, and it ends more than 20 m
/// from the threat. Before the mind it fled in a straight line away, over the edge.
#[test]
fn a_fleeing_walker_does_not_flee_over_a_cliff() {
    for seed in 0..16_u64 {
        let threat = Vec3::new(-6.0, 0.0, 0.25 * seed as f32 - 2.0);
        let mut lab = Lab::new(seed, Vec2::ZERO);
        lab.beast.mood = fleeing(threat);
        lab.robot = threat;
        let drop = DROP * lab.species.body.height.max(0.15);
        let aim = Lab::aim(Vec2::ZERO);
        for frame in 0..(12.0 / DT) as usize {
            lab.step(&aim, &cliff);
            let under = cliff(lab.at());
            assert!(
                under >= -drop,
                "seed {seed}, frame {frame}: fled {under} m down the cliff"
            );
        }
        let away = lab.at().distance(Vec2::new(threat.x, threat.z));
        let least = (3.0 * lab.species.history.speed).min(20.0);
        assert!(away > least, "seed {seed}: only {away} m from what it fled");
    }
}

/// On open flat ground a fleeing animal still runs straight away from the threat: the mind changes
/// nothing where nothing is in the way.
#[test]
fn a_fleeing_walker_runs_straight_away_on_open_ground() {
    let threat = Vec3::new(-6.0, 0.0, 0.0);
    let mut lab = Lab::new(2, Vec2::ZERO);
    lab.beast.mood = fleeing(threat);
    lab.robot = threat;
    let aim = Lab::aim(Vec2::new(2.0, 0.0));
    for _ in 0..(6.0 / DT) as usize {
        lab.step(&aim, &|_| 0.0);
    }
    let at = lab.at();
    let least = 2.0 * lab.species.history.speed;
    assert!(at.x > least, "it fled only to {at}, under {least} m");
    assert!(
        at.y.abs() < 0.25 * at.x,
        "it veered to {at} with nothing in its way"
    );
}
