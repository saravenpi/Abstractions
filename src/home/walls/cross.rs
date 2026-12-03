//! Where a short move meets the shell of the habitat, in the axes of the habitat: from outside, the
//! outer faces of its walls, the top of its roof and the underside of its floor; from inside, the
//! inner faces of its walls, its ceiling and its floor. The doorway lets a move through over the part
//! of it the leaf has slid off. Two boxes and a few divisions: cheap enough for every particle near
//! the house, and nothing at all for one far from it.

use bevy::prelude::*;

use super::super::door::{LEAF, SLIDE};
use super::super::habitat::{DOOR, DOORWAY, SIZE, THICK};

/// A box in the axes of the habitat: its lowest and its highest corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Block {
    /// The lowest corner.
    pub lo: Vec3,
    /// The highest corner.
    pub hi: Vec3,
}

impl Block {
    /// Returns true when `at` lies in the box or on its faces.
    pub fn holds(&self, at: Vec3) -> bool {
        at.cmpge(self.lo).all() && at.cmple(self.hi).all()
    }
}

/// The outside of the shell: the outer faces of the walls, the top of the roof and the underside of
/// the floor.
pub const OUTER: Block = Block {
    lo: Vec3::new(-SIZE.x * 0.5, -THICK.2, -SIZE.z * 0.5),
    hi: Vec3::new(SIZE.x * 0.5, SIZE.y + THICK.3, SIZE.z * 0.5),
};

/// The air inside the shell: between the inner faces of the outer walls, from the floor to the
/// ceiling.
pub const INNER: Block = Block {
    lo: Vec3::new(-SIZE.x * 0.5 + THICK.0, 0.0, -SIZE.z * 0.5 + THICK.0),
    hi: Vec3::new(SIZE.x * 0.5 - THICK.0, SIZE.y, SIZE.z * 0.5 - THICK.0),
};

/// Returns true when the move from `a` along `way` comes within the sphere round the shell: a move
/// that does not cannot meet it.
fn near(a: Vec3, way: Vec3) -> bool {
    let middle = (OUTER.lo + OUTER.hi) * 0.5;
    let half = (OUTER.hi - OUTER.lo) * 0.5;
    let along = ((middle - a).dot(way) / way.length_squared().max(1e-12)).clamp(0.0, 1.0);
    (a + way * along).distance_squared(middle) <= half.length_squared()
}

/// Returns the shares of a move from `at` by `step` along one axis at which it is between `lo` and
/// `hi`, earliest first: all of them when it moves across the axis inside the span, none outside it.
fn span((lo, hi): (f32, f32), at: f32, step: f32) -> Option<(f32, f32)> {
    if step.abs() < 1e-9 {
        return (lo..=hi)
            .contains(&at)
            .then_some((f32::NEG_INFINITY, f32::INFINITY));
    }
    let (first, last) = ((lo - at) / step, (hi - at) / step);
    Some((first.min(last), first.max(last)))
}

/// Returns the shares of the move from `a` along `way` at which its line enters `block` and leaves
/// it, each with the axis of the face it crosses there, or nothing when the line misses the box.
fn slab(block: &Block, a: Vec3, way: Vec3) -> Option<((f32, usize), (f32, usize))> {
    let (mut enter, mut leave) = ((f32::NEG_INFINITY, 0), (f32::INFINITY, 0));
    for axis in 0..3 {
        let (first, last) = span((block.lo[axis], block.hi[axis]), a[axis], way[axis])?;
        if first > enter.0 {
            enter = (first, axis);
        }
        if last < leave.0 {
            leave = (last, axis);
        }
    }
    (enter.0 <= leave.0).then_some((enter, leave))
}

/// Returns true when the point `at` of the front wall, crossed across `axis`, lies in the part of the
/// doorway the leaf has slid off when it has slid `open` of its way.
fn passes(at: Vec3, axis: usize, open: f32) -> bool {
    let left = DOOR.x - DOORWAY.x * 0.5;
    let edge = (DOOR.x + DOORWAY.x * 0.5).min(DOOR.x - LEAF.x * 0.5 + SLIDE * open);
    axis == 2 && at.z > 0.0 && (0.0..=DOORWAY.y).contains(&at.y) && (left..=edge).contains(&at.x)
}

/// Returns the share of the move from `a` to `b` at which it first meets the shell, and the unit
/// normal of the face it meets there, turned toward `a`, with the door slid `open` of its way. A move
/// that starts in the thickness of a wall or in the doorway meets nothing.
pub fn meet(a: Vec3, b: Vec3, open: f32) -> Option<(f32, Vec3)> {
    let way = b - a;
    if !near(a, way) {
        return None;
    }
    let (share, axis) = match (INNER.holds(a), OUTER.holds(a)) {
        (true, _) => slab(&INNER, a, way)?.1,
        (false, false) => slab(&OUTER, a, way)?.0,
        (false, true) => return None,
    };
    if !(0.0..=1.0).contains(&share) || passes(a + way * share, axis, open) {
        return None;
    }
    Some((share, -Vec3::AXES[axis] * way[axis].signum()))
}
