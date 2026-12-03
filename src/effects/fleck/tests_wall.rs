//! Tests of flecks and the habitat: a fleck thrown at its wall from outside never ends inside, a drop
//! ends on the wall and a chunk falls along it, and a fleck thrown inside lands on its floor.

use bevy::prelude::*;

use super::fly::step;
use super::pool::Fleck;
use super::rest::Kind;
use super::wall::{floor, stop};
use crate::home::Walls;

/// Gravity of the home planet, metres per second squared.
const PULL: Vec3 = Vec3::new(0.0, -9.81, 0.0);

/// Seconds of one step.
const DT: f32 = 1.0 / 60.0;

/// The habitat with the middle of its floor at the render origin, its door shut.
const HOUSE: Walls = Walls {
    origin: Vec3::ZERO,
    turn: Quat::IDENTITY,
    open: 0.0,
};

/// Throws a fleck of `kind` from `from` at `velocity` for two seconds against the house; returns
/// every place it was in and whether it still flies.
fn throw(kind: Kind, from: Vec3, velocity: Vec3) -> (Vec<Vec3>, bool) {
    let mut fleck = Fleck {
        live: true,
        velocity,
        radius: 0.03,
        kind,
        ..Fleck::default()
    };
    let mut place = Transform::from_translation(from);
    let mut seen = vec![from];
    for _ in 0..120 {
        let at = place.translation;
        (place.translation, fleck.velocity) = step(at, fleck.velocity, (PULL, 1.0), (0.03, DT));
        if !stop(&mut fleck, &mut place, at, Some(&HOUSE)) {
            seen.push(place.translation);
            return (seen, false);
        }
        seen.push(place.translation);
    }
    (seen, true)
}

/// Drops, sparks and chunks thrown hard at the side, the back and the front of the house from a few
/// metres out never end inside it; a drop ends on the wall, a chunk falls on along it.
#[test]
fn a_fleck_thrown_at_a_wall_never_ends_inside() {
    let throws = [
        (Vec3::new(-10.0, 1.5, 0.0), Vec3::new(25.0, 2.0, 0.0)),
        (Vec3::new(0.0, 1.0, -8.0), Vec3::new(0.0, 3.0, 30.0)),
        (Vec3::new(-2.0, 1.2, 8.0), Vec3::new(0.0, 1.0, -20.0)),
    ];
    for (from, velocity) in throws {
        for kind in [Kind::Drop, Kind::Spark, Kind::Chunk] {
            let (seen, flying) = throw(kind, from, velocity);
            for at in &seen {
                assert!(!HOUSE.inside(*at), "{kind:?} from {from}: inside at {at}");
            }
            assert_eq!(flying, kind == Kind::Chunk, "{kind:?} from {from}");
        }
    }
}

/// A fleck thrown inside the habitat takes its floor as its ground, and one thrown outside keeps its
/// own.
#[test]
fn a_fleck_thrown_inside_lands_on_the_floor() {
    let mut fleck = Fleck::default();
    let from = Vec3::new(0.5, 1.2, 0.0);
    floor(&mut fleck, from, Some(&HOUSE));
    assert_eq!(fleck.plane, Some((Vec3::ZERO - from, Vec3::Y)));
    let mut outside = Fleck::default();
    floor(&mut outside, Vec3::new(0.0, 1.0, 9.0), Some(&HOUSE));
    assert_eq!(outside.plane, None);
}
