//! Tests of the share of the sky dug ground sees.

use bevy::prelude::*;

use super::grid::Field;
use super::sky::sky;

/// Level ground ten cells up, with a square pit `half` cells out from the column at the origin each way,
/// dug down to four cells up.
struct Pit {
    /// Cells from the middle of the pit to its walls.
    half: i32,
}

/// Height in cells of the ground around the pit.
const GROUND: i32 = 10;

/// Height in cells of the floor of the pit.
const FLOOR: i32 = 4;

impl Field for Pit {
    /// Returns a point solid under the ground and out of the pit, or under its floor.
    fn point(&self, p: IVec3) -> (i8, u8) {
        let inside = p.x.abs() < self.half && p.z.abs() < self.half;
        let top = if inside { FLOOR } else { GROUND };
        (if p.y < top { -16 } else { 16 }, 0)
    }

    /// Returns true: every column is drawn.
    fn open(&self, _column: IVec2) -> bool {
        true
    }

    /// Returns the level ground around the pit.
    fn floor(&self, _x: f32, _z: f32) -> f32 {
        GROUND as f32
    }

    /// Returns the ground before the pit was dug.
    fn ground(&self, p: IVec3) -> (i8, u8) {
        (if p.y < GROUND { -16 } else { 16 }, 0)
    }
}

/// The undug top sees the whole sky, a pit floor sees part of it, a wider pit more of it, and a floor
/// by a wall less than one in the middle.
#[test]
fn a_pit_floor_sees_part_of_the_sky() {
    let (narrow, wide) = (Pit { half: 4 }, Pit { half: 12 });
    let floor = Vec3::new(0.0, FLOOR as f32, 0.0);
    assert_eq!(sky(&narrow, Vec3::new(30.0, GROUND as f32, 30.0)), 1.0);
    let (low, high) = (sky(&narrow, floor), sky(&wide, floor));
    assert!(low < 0.5, "a narrow pit hides little: {low}");
    assert!(
        high > low,
        "a wider pit hides as much: {high} against {low}"
    );
    let by_wall = sky(&wide, Vec3::new(10.0, FLOOR as f32, 0.0));
    assert!(
        by_wall < high,
        "the wall hides nothing: {by_wall} against {high}"
    );
}
