//! The floor of dug ground under a point: what lies on the ground of a hole rests on it. It is read
//! from the bricks of the living regions, down the lattice columns around the point, so it follows a
//! carve as soon as the region took it in and waits for no collider.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::key::locate;
use super::lit::Lit;
use super::live::Live;
use super::region::holds;
use super::tune::{BRICK, CELL};
use crate::universe::BodyId;

/// What the living regions say of the ground at a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Bed {
    /// No living region draws the ground there: the height field does.
    Field,
    /// The dug ground lies at this height above sea level there, in metres.
    Floor(f64),
    /// A region draws the ground there and has no floor within reach of the point.
    Lost,
}

/// Returns the height in cells of the floor of `live` in the lattice column of `p`, looked for from
/// `p`: the first solid point under it within `down` cells when `p` lies in the air, or the top of the
/// ground that holds it when air lies within `up` cells over it. Nothing when neither is found.
fn floor_in(live: &Live, p: IVec3, (up, down): (i32, i32)) -> Option<f64> {
    let far = |y: i32| f64::from(live.point(IVec3::new(p.x, y, p.z)).0);
    let top = match far(p.y) >= 0.0 {
        true => p.y,
        false => (p.y + 1..=p.y + up).find(|y| far(*y) >= 0.0)?,
    };
    let low = (top - down..top).rev().find(|y| far(*y) < 0.0)?;
    let (over, under) = (far(low + 1), far(low));
    Some(f64::from(low + 1) - over / (over - under))
}

/// Returns the height in cells of the floor of `live` at `local`, in cells of its lattice, looked for
/// as [`floor_in`] does: the floors of the four lattice columns around it, blended, where they lie
/// within a cell of each other, else that of the nearest column, since beside a wall a blend would
/// end inside the wall.
pub(super) fn floor_at(live: &Live, local: DVec3, reach: (i32, i32)) -> Option<f64> {
    let near = floor_in(live, local.round().as_ivec3(), reach)?;
    let (low, y) = (local.floor().as_ivec3(), local.y.round() as i32);
    let part = local - local.floor();
    let at = |a: i32, b: i32| floor_in(live, IVec3::new(low.x + a, y, low.z + b), reach);
    let (Some(a), Some(b), Some(c), Some(d)) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1)) else {
        return Some(near);
    };
    let (least, most) = (a.min(b).min(c).min(d), a.max(b).max(c).max(d));
    if most - least > 1.0 {
        return Some(near);
    }
    let (front, back) = (a + (b - a) * part.x, c + (d - c) * part.x);
    Some(front + (back - front) * part.z)
}

impl Lit {
    /// Returns the floor of the dug ground of planet `body` under planet position `pos`, looked for
    /// `reach.0` metres up when `pos` lies in the ground and `reach.1` metres down when it lies in
    /// the air: [`Bed::Field`] where no living region draws the ground.
    pub fn bed(&self, body: BodyId, pos: DVec3, reach: (f32, f32)) -> Bed {
        if self.body != Some(body) || self.regions.is_empty() {
            return Bed::Field;
        }
        let (key, local) = locate(pos, self.scale);
        let p = local.round().as_ivec3();
        let column = p.xz().div_euclid(IVec2::splat(BRICK));
        let held = |live: &&Live| holds(live.foot, column);
        let Some(live) = self.regions.get(&key).filter(held) else {
            return Bed::Field;
        };
        let cells = |metres: f32| (metres / CELL).ceil() as i32;
        match floor_at(live, local, (cells(reach.0), cells(reach.1))) {
            Some(height) => Bed::Floor(height * f64::from(CELL)),
            None => Bed::Lost,
        }
    }
}
