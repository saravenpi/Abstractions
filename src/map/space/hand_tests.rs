//! Map tests: the pointer picks the right ball of the 3D view.

use bevy::prelude::*;

use super::under;
use crate::computer::{REACH, SIZE};
use crate::map::space::draw::to_map;

/// A point 30 pixels off a ball lies past the reach of the pointer, so only its drawn size can pick it.
const _: () = assert!(30.0 > REACH);

/// The pointer picks the nearest ball within reach, nothing on empty map, and a ball drawn
/// large anywhere inside it.
#[test]
fn the_pointer_picks_the_ball_under_it() {
    let small = (3, Vec2::new(0.5, 0.0), 2.0);
    let other = (5, Vec2::new(0.6, 0.0), 2.0);
    let large = (7, Vec2::new(-0.5, 0.0), 40.0);
    let spots = [small, other, large];
    let near = |spot: (usize, Vec2, f32), by: Vec2| to_map(spot.1) + by;
    assert_eq!(under(&spots, near(small, Vec2::X * -2.0), 1.0), Some(3));
    assert_eq!(under(&spots, near(other, Vec2::X * 2.0), 1.0), Some(5));
    assert_eq!(under(&spots, Vec2::new(0.5 * SIZE, 10.0), 1.0), None);
    assert_eq!(under(&spots, near(large, Vec2::Y * 30.0), 1.0), Some(7));
    assert_eq!(under(&spots, near(large, Vec2::Y * 30.0), 4.0), None);
}
