//! Wear: seeded scars, pale streaks across the back and the flanks of the trunk, more on fighters, on
//! old animals and on the largest animal of a planet. Each scar lies on one side only.

use bevy::math::{Vec2, Vec3};

use super::super::math::ease;
use super::genes::Genes;
use super::tune::{SCAR_LONG, SCAR_WIDE, SCARS, SCARS_MOST};
use crate::universe::hash::child;

/// One scar: its side, -1 left or 1 right, and its two ends seen from the side, as height and depth
/// in the body frame at rest.
pub type Streak = (f32, Vec2, Vec2);

/// Returns every scar a species seeded by `seed` can carry, laid over its trunk of centre and extent
/// `trunk` on a body `length` metres long; an animal shows the first ones, more with age.
pub fn streaks(seed: u64, trunk: (Vec3, Vec3), length: f32) -> [Streak; SCARS_MOST] {
    std::array::from_fn(|k| streak(child(seed ^ 0x5CA2, k as u64), trunk, length))
}

/// Returns how much of a scar lies at `at`, in the body frame at rest, on an animal of `genes` at
/// `age`, from 0 young to 1 old: 1 in the middle of a scar, 0 off every scar.
pub fn scar(genes: &Genes, at: Vec3, age: f32) -> f32 {
    let count = (SCARS * genes.wear * age.clamp(0.0, 1.0)).round() as usize;
    let wide = (SCAR_WIDE.0 * genes.length).max(SCAR_WIDE.1);
    let point = Vec2::new(at.y, at.z);
    genes.scars[..count.min(SCARS_MOST)]
        .iter()
        .filter(|&&(side, ..)| side * at.x > 0.0)
        .map(|&(_, a, b)| 1.0 - ease(distance(point, a, b) / wide))
        .fold(0.0, f32::max)
}

/// Returns the scar seeded by `seed` over a trunk of centre and extent `trunk` on a body `length`
/// metres long.
fn streak(seed: u64, (centre, size): (Vec3, Vec3), length: f32) -> Streak {
    let roll = |salt: u64| (child(seed, salt) >> 40) as f32 / (1u64 << 24) as f32;
    let side = if roll(1) < 0.5 { -1.0 } else { 1.0 };
    let middle = Vec2::new(
        centre.y + (roll(2) - 0.2) * 0.5 * size.y,
        centre.z + (roll(3) - 0.5) * 0.8 * size.z,
    );
    let turn = (roll(4) - 0.5) * 2.1;
    let half = SCAR_LONG * length * (0.6 + roll(5));
    let reach = Vec2::new(turn.sin(), turn.cos()) * half;
    (side, middle - reach, middle + reach)
}

/// Returns the distance from `p` to the segment from `a` to `b`.
fn distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let line = b - a;
    let t = ((p - a).dot(line) / line.length_squared().max(1e-8)).clamp(0.0, 1.0);
    p.distance(a + line * t)
}
