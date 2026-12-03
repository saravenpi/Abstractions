//! Bodies the tests of a death lay down: hand-built ones of every kind, and every plan and archetype the
//! generator grows on the ground, with the carcass keys they are laid with.

use super::super::fixtures::quadruped_with;
use super::super::fixtures_legs::{biped, crawler};
use super::super::fixtures_life::grown;
use super::super::fixtures_soft::{flyer, jelly, snake};
use crate::life::Habitat;
use crate::life::body::Body;

/// Carcass keys every body is laid with.
pub const KEYS: [u64; 4] = [1, 2, 7, 40];

/// Returns the hand-built bodies: two quadrupeds, one with a long neck, a biped, a crawler, a snake, a
/// jelly and a flyer.
pub fn built() -> Vec<(String, Body)> {
    let bodies = [
        quadruped_with(1, 0.4),
        quadruped_with(4, 0.35),
        biped(),
        crawler(3, 1.2),
        snake(),
        jelly(),
        flyer(),
    ];
    bodies
        .into_iter()
        .enumerate()
        .map(|(i, b)| (format!("built {i}"), b))
        .collect()
}

/// Returns every body: the hand-built ones and those grown on the ground for every plan and archetype.
pub fn bodies() -> Vec<(String, Body)> {
    let grown = grown(Habitat::Ground).into_iter().map(|g| {
        let name = format!("{:?} {} at {} kg", g.plan, g.archetype, g.mass);
        (name, g.body)
    });
    built().into_iter().chain(grown).collect()
}
