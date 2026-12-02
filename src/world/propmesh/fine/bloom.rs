//! Flowers and fruit of a near plant. A flower is one or two whorls of petals round a heart: the number of
//! petals and of whorls is a rule of the species, the second whorl stands in the gaps of the first. A fruit
//! is a ball that hangs from the spot its flower opens on. Both hold the spot inside them, and the spot is a
//! point on or in the wood they grow from, so neither floats.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::grower::Grower;
use super::pipe::{Card, ball, card};
use crate::world::propmesh::cover::Leaf;

/// Linear RGB of the heart of a flower.
const HEART: [f32; 3] = [0.8, 0.55, 0.05];

/// Most flowers or fruit one plant shows.
const MOST: usize = 10;

/// Returns the petals in one whorl and the whorls of the flowers of the species of `g`.
pub fn rule(g: &Grower) -> (u32, u32) {
    (4 + g.recipe.seed % 5, 1 + (g.recipe.seed / 7) % 2)
}

/// Adds a flower `size` metres across at `at`, open towards `up`, in `colour`.
pub fn flower(g: &mut Grower, at: Vec3, (up, size): (Vec3, f32), colour: [f32; 3]) {
    let up = up.normalize_or(Vec3::Y);
    let (u, v) = up.any_orthonormal_pair();
    let (petals, whorls) = rule(g);
    for (whorl, k) in (0..whorls).flat_map(|w| (0..petals).map(move |k| (w, k))) {
        let a = (k as f32 + 0.5 * whorl as f32) / petals as f32 * TAU;
        let (out, cup) = (u * a.cos() + v * a.sin(), 0.35 + 0.5 * whorl as f32);
        let long = 0.5 * size * (1.0 - 0.3 * whorl as f32);
        let petal = Card {
            from: at,
            along: (out * cup.cos() + up * cup.sin()) * long,
            side: up.cross(out) * long * 0.5 * Leaf::Petal.aspect(),
            bend: -up * long * 0.3,
            leaf: Leaf::Petal,
            colour: colour.map(|c| c * (1.0 - 0.15 * whorl as f32)),
            puff: at - up * size,
            rows: 2,
        };
        card(&mut g.leaf, &petal);
    }
    ball(&mut g.wood, at + up * size * 0.03, (size * 0.09, up), HEART);
}

/// Dresses `g` at `spots`, each a place on or in its wood and the direction a flower opens in there: a
/// flower `size` metres across on each of the first ten while the species is in flower, and a fruit that
/// hangs from the same spot, its top round the spot, while it is in fruit. A young plant neither flowers nor
/// fruits.
pub fn dress(g: &mut Grower, spots: &[(Vec3, Vec3)], size: f32) {
    let (flowers, fruit) = (g.recipe.flowers, g.recipe.fruit);
    if g.recipe.age == 0 {
        return;
    }
    for &(at, up) in spots.iter().take(MOST) {
        if let Some(colour) = flowers {
            flower(g, at, (up, size), colour);
        }
        if let Some(colour) = fruit {
            let hung = at - Vec3::Y * size * 0.3;
            ball(&mut g.wood, hung, (size * 0.4, Vec3::Y), colour);
        }
    }
}
