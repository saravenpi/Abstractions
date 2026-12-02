//! The ring of ways an animal weighs before it moves: how much it wants each way and how dangerous
//! each way is, after Andrew Fray's context steering. The wants never override a danger: the least
//! dangerous ways are kept, and the best want among them wins.

use std::f32::consts::TAU;

use bevy::math::Vec2;

use super::tune::{BAND, HOLD, SIDE};

/// Ways around an animal its ring holds, a twelfth of a turn apart.
pub const SLOTS: usize = 12;

/// Danger from which a way is never taken: a cliff, deep water, a wall, a hole.
pub const HARD: f32 = 1.0;

/// What an animal wants of each way around it and how dangerous each is.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Ring {
    /// How much it wants each way, 0 for a way it never takes.
    pub interest: [f32; SLOTS],
    /// How dangerous each way is, from 0 to [`HARD`].
    pub danger: [f32; SLOTS],
}

/// Returns the flat unit way of slot `i`, `(x, z)` in the frame of the animal.
pub fn way(i: usize) -> Vec2 {
    let angle = i as f32 * TAU / SLOTS as f32;
    Vec2::new(angle.cos(), angle.sin())
}

/// Returns the slot whose way is nearest the flat way `dir`.
pub fn slot(dir: Vec2) -> usize {
    let angle = dir.y.atan2(dir.x).rem_euclid(TAU);
    (angle * SLOTS as f32 / TAU).round() as usize % SLOTS
}

impl Ring {
    /// Wants the ways around the unit way `dir` by up to `weight`: most along it, less to its sides, and
    /// nothing from a little behind the side on, so an animal goes round a thing and never turns back.
    pub fn seek(&mut self, dir: Vec2, weight: f32) {
        for (i, interest) in self.interest.iter_mut().enumerate() {
            let along = (way(i).dot(dir) + SIDE) / (1.0 + SIDE);
            *interest = interest.max(weight * along.max(0.0));
        }
    }

    /// Marks the ways within the cone around the unit way `dir`, whose half angle has the cosine `cos`,
    /// as dangerous as `level`.
    pub fn shun(&mut self, dir: Vec2, cos: f32, level: f32) {
        for (i, danger) in self.danger.iter_mut().enumerate() {
            if way(i).dot(dir) >= cos {
                *danger = danger.max(level);
            }
        }
    }

    /// Returns how good slot `i` is for a body that goes the unit way `held` now: what it wants of it,
    /// and a little more for a way near the one it already goes, so it does not flip between two.
    fn score(&self, i: usize, held: Vec2) -> f32 {
        self.interest[i] + HOLD * way(i).dot(held).max(0.0)
    }

    /// Returns true when slot `i` may be taken: wanted, under [`HARD`], and within [`BAND`] of the least
    /// dangerous way.
    fn open(&self, i: usize) -> bool {
        let least = self.danger.iter().copied().fold(f32::INFINITY, f32::min);
        self.interest[i] > 0.0 && self.danger[i] < HARD && self.danger[i] <= least + BAND
    }

    /// Returns the unit way to go for a body that goes the unit way `held` now, or nothing when no way
    /// is both wanted and safe: the best of the open ways, leant towards the better of its two
    /// neighbours when both are open, by the peak of the curve through the three.
    pub fn pick(&self, held: Vec2) -> Option<Vec2> {
        let order = |a: &usize, b: &usize| self.score(*a, held).total_cmp(&self.score(*b, held));
        let best = (0..SLOTS).filter(|i| self.open(*i)).max_by(order)?;
        let (left, right) = ((best + SLOTS - 1) % SLOTS, (best + 1) % SLOTS);
        if !self.open(left) || !self.open(right) {
            return Some(way(best));
        }
        let (l, a, r) = (
            self.score(left, held),
            self.score(best, held),
            self.score(right, held),
        );
        let bend = l - 2.0 * a + r;
        let lean = if bend < -1e-4 {
            0.5 * (l - r) / bend
        } else {
            0.0
        };
        let side = if lean > 0.0 { right } else { left };
        let share = lean.abs().min(0.5);
        Some(way(best).lerp(way(side), share).normalize_or(way(best)))
    }
}
