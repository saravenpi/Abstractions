//! Tests of soft sprites and the habitat: a puff raised outside that rolls at the house stops against
//! its wall and never shows inside it, and one far from the house rolls on as it did.

use bevy::prelude::*;

use super::Look;
use super::pool::Sprite;
use super::sim::{advance, walled};
use crate::home::Walls;

/// Gravity of the home planet, metres per second squared.
const PULL: Vec3 = Vec3::new(0.0, -9.81, 0.0);

/// The habitat with the middle of its floor at the render origin, its door shut.
const HOUSE: Walls = Walls {
    origin: Vec3::ZERO,
    turn: Quat::IDENTITY,
    open: 0.0,
};

/// Returns a billow of dust at `at` rolling at `velocity` over level ground under it.
fn billow(at: Vec3, velocity: Vec3) -> Sprite {
    Sprite {
        at,
        velocity,
        radius: 0.6,
        grow: 0.8,
        age: 0.0,
        life: 4.0,
        colour: [0.6; 3],
        alpha: 0.5,
        ground: (Vec3::new(0.0, -0.4, 0.0), Vec3::Y),
        look: Look::Gas,
    }
}

/// A billow rolled hard at the side wall from two metres out stops against it, wherever the sheet
/// stands, and never comes inside; the same billow far away rolls the way it would without the house.
#[test]
fn a_puff_raised_outside_never_shows_inside() {
    for origin in [Vec3::ZERO, Vec3::new(3.0, -1.0, 2.0)] {
        let walls = Walls { origin, ..HOUSE };
        let mut sprite = billow(Vec3::new(-9.0, 0.5, 0.0), Vec3::new(12.0, 0.0, 0.0));
        for _ in 0..240 {
            let Some(next) = advance(sprite, (PULL, 1.0), 1.0 / 60.0) else {
                break;
            };
            sprite = walled(next, sprite.at, (&walls, origin));
            assert!(!walls.inside(origin + sprite.at), "inside at {}", sprite.at);
        }
        assert!(sprite.at.x < -7.0, "it went past the wall: {}", sprite.at);
    }
    let far = billow(Vec3::new(-40.0, 0.5, 0.0), Vec3::X * 12.0);
    let rolled = advance(far, (PULL, 1.0), 1.0 / 60.0).expect("alive");
    assert_eq!(walled(rolled, far.at, (&HOUSE, Vec3::ZERO)), rolled);
}
