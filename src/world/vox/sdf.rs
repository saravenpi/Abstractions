//! The shapes of the ops as signed distances, in whole 1/32 cells from whole lattice points: integer
//! work only, so every machine that replays the same ops stores the same bricks.

use bevy::math::I64Vec3;
use bevy::prelude::*;

use super::op::Mode;
use super::tune::{LEVEL_DOWN, LEVEL_UP, STEPS};

/// Returns the length of `v`, counted in units `scale` times finer than its own, rounded down.
fn length(v: I64Vec3, scale: i64) -> i64 {
    let sum = v.x * v.x + v.y * v.y + v.z * v.z;
    (sum as u64 * (scale * scale) as u64).isqrt() as i64
}

/// Returns the distance from lattice point `p` to the sphere around `centre_q4`, in quarter cells, of
/// radius `r_q4` quarter cells.
pub fn sphere(p: IVec3, centre_q4: IVec3, r_q4: i32) -> i32 {
    let quarter = i64::from(STEPS / 4);
    let off = p.as_i64vec3() * 4 - centre_q4.as_i64vec3();
    (length(off, quarter) - i64::from(r_q4) * quarter) as i32
}

/// Returns the distance from lattice point `p` to the box between lattice points `min` and `max`.
pub fn cuboid(p: IVec3, min: IVec3, max: IVec3) -> i32 {
    let q = (min - p).max(p - max).as_i64vec3();
    let outside = length(q.max(I64Vec3::ZERO), i64::from(STEPS));
    let inside = q.max_element().min(0) * i64::from(STEPS);
    (outside + inside) as i32
}

/// Returns the distance from lattice point `p` to the upright cylinder of `radius` cells around the
/// column of `centre`, from height `low` to height `high` in cells.
pub fn column(p: IVec3, (centre, radius): (IVec3, i32), (low, high): (i32, i32)) -> i32 {
    let off = I64Vec3::new(i64::from(p.x - centre.x), 0, i64::from(p.z - centre.z));
    let across = length(off, i64::from(STEPS)) - i64::from(radius * STEPS);
    let along = i64::from((low - p.y).max(p.y - high) * STEPS);
    across.max(along) as i32
}

/// Returns a distance in steps held in the range a point stores.
fn held(d: i32) -> i8 {
    d.clamp(-127, 127) as i8
}

/// Returns the point `(d, m)` once the shape at distance `s` is carved out of it or filled into it. A
/// fill gives its material to the air it fills only: ground already solid keeps its own.
pub fn shaped(s: i32, mode: Mode, (d, m): (i8, u8)) -> (i8, u8) {
    match mode {
        Mode::Carve => (held(i32::from(d).max(-s)), m),
        Mode::Fill(stuff) => {
            let filled = s <= 0 && d > 0;
            (held(i32::from(d).min(s)), if filled { stuff } else { m })
        }
    }
}

/// Returns the point `(d, m)` at lattice point `p` once levelled at the height of `centre` over
/// `radius` cells: the ground above is carved and the ground just under it filled with `stuff`.
pub fn levelled(p: IVec3, (centre, radius): (IVec3, i32), stuff: u8, point: (i8, u8)) -> (i8, u8) {
    let up = column(p, (centre, radius), (centre.y, centre.y + LEVEL_UP));
    let down = column(p, (centre, radius), (centre.y - LEVEL_DOWN, centre.y));
    shaped(down, Mode::Fill(stuff), shaped(up, Mode::Carve, point))
}
