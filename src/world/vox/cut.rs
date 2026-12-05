//! The cut of the height field: a cell of a chunk mesh or of its collider whose middle lies in a brick
//! column of the footprint is left out, by the rule cave mouths use, and the region draws that ground.

use bevy::prelude::*;

use super::region::holds;
use super::tune::{BRICK, CELL};

/// Returns true when cell `(i, j)` of a chunk grid of `step` metres lies in footprint `foot`.
pub fn cuts_cell(foot: u64, step: f32, (i, j): (usize, usize)) -> bool {
    if foot == 0 {
        return false;
    }
    let middle = Vec2::new(i as f32 + 0.5, j as f32 + 0.5) * step;
    let column = (middle / (BRICK as f32 * CELL)).floor().as_ivec2();
    holds(foot, column)
}
