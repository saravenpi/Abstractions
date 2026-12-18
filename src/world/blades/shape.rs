//! The shape of a blade that bends: which blades have one, the rungs it adds to the three corners every blade
//! has, and the triangles of both kinds of blade.
//!
//! A plain blade is one triangle: two corners at its root and its tip. A blade that bends has two rungs
//! between them, a pair of corners each, so its strip is five triangles and follows the curve the vertex
//! shader of `blades.wesl` bends it along. Only the blades of the bands built near the camera bend.

use super::tune::FINE;

/// The corners a blade that bends adds, as the first uv of each: the left and the right edge of the lower
/// rung, then of the upper one, with the share of the length of the blade each rung stands at.
pub const RUNGS: [[f32; 2]; 4] = [[-1.0, 0.35], [1.0, 0.35], [-1.0, 0.70], [1.0, 0.70]];

/// Returns whether a blade of rank `rank` bends.
pub fn fine(rank: f32) -> bool {
    rank >= FINE
}

/// Returns the corner numbers of the triangles of a mesh of blades whose first `count` corners are the three
/// of every blade, and where the blades that start at the corners `bent`, in rising order, each have their
/// rungs after those, in that order.
pub fn indices(count: usize, bent: &[u32]) -> Vec<u32> {
    let count = count as u32;
    let mut out = Vec::with_capacity(count as usize + 12 * bent.len());
    let mut next = bent.iter().copied().enumerate().peekable();
    for b in (0..count).step_by(3) {
        let Some((k, _)) = next.next_if(|(_, first)| *first == b) else {
            out.extend([b, b + 1, b + 2]);
            continue;
        };
        let e = count + RUNGS.len() as u32 * k as u32;
        let strip = [
            b,
            b + 1,
            e + 1,
            b,
            e + 1,
            e,
            e,
            e + 1,
            e + 3,
            e,
            e + 3,
            e + 2,
        ];
        out.extend(strip);
        out.extend([e + 2, e + 3, b + 2]);
    }
    out
}

#[cfg(test)]
#[path = "tests_shape.rs"]
mod tests;
