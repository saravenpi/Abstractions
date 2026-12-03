//! Tests of the grounds of the habitat of the base in the mind: no animal walks into them, not even for
//! a goal inside them, and one whose place lies past them goes round them.

use bevy::math::{Vec2, Vec3};

use super::rig::{DT, Lab};

/// The grounds of the habitat in these tests: their middle `(x, z)` and their radius in metres.
const HOUSE: (Vec2, f32) = (Vec2::new(14.0, 0.0), 5.0);

/// The flat ground of these tests.
fn flat(_: Vec2) -> f32 {
    0.0
}

/// Returns individual `seed` standing at the origin, with the grounds of [`HOUSE`] in its world.
fn lab(seed: u64) -> Lab {
    let mut lab = Lab::new(seed, Vec2::ZERO);
    let middle = lab.beast.spot.planet(Vec3::new(HOUSE.0.x, 0.0, HOUSE.0.y));
    lab.minds.house = Some((middle, HOUSE.1));
    lab
}

/// Walks `lab` towards `place` for `seconds` and returns the nearest it came to the middle of the
/// grounds.
fn nearest(lab: &mut Lab, place: Vec2, seconds: f32) -> f32 {
    let aim = Lab::aim(place);
    (0..(seconds / DT) as usize).fold(f32::INFINITY, |near, _| {
        lab.step(&aim, &flat);
        near.min(lab.at().distance(HOUSE.0))
    })
}

/// An animal whose place is the middle of the grounds, as a hunter's is when its prey went indoors,
/// stops at their edge for 40 seconds, for 8 individuals: what it goes for does not open them.
#[test]
fn no_animal_walks_into_the_grounds_for_a_goal_inside() {
    for seed in 0..8_u64 {
        let near = nearest(&mut lab(seed), HOUSE.0, 40.0);
        assert!(
            near > HOUSE.1,
            "seed {seed}: it came {near} m from the middle of grounds {} m round",
            HOUSE.1
        );
    }
}

/// An animal whose place lies 14 m past the grounds, on the line through their middle, never walks into
/// them and is past their middle after 60 seconds, for 8 individuals.
#[test]
fn an_animal_goes_round_the_grounds() {
    for seed in 0..8_u64 {
        let mut lab = lab(seed);
        let near = nearest(&mut lab, Vec2::new(28.0, 0.0), 60.0);
        assert!(
            near > HOUSE.1,
            "seed {seed}: it came {near} m from the middle"
        );
        let at = lab.at();
        assert!(
            at.x > HOUSE.0.x,
            "seed {seed}: it stayed at {at}, short of the grounds"
        );
    }
}
