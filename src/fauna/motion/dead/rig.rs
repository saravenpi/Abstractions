//! Bodies the tests of a death lay down: hand-built ones of every kind, their limbs drawn as the
//! generator draws them, and every plan and archetype the generator grows on the ground, with the
//! carcass keys they are laid with.

use super::super::fixtures::quadruped_with;
use super::super::fixtures_legs::{biped, crawler};
use super::super::fixtures_life::grown;
use super::super::fixtures_soft::{flyer, jelly, snake};
use super::super::frame::{Role, roles};
use crate::life::Habitat;
use crate::life::body::{Body, ShapeKind};

/// Carcass keys every body is laid with.
pub const KEYS: [u64; 4] = [1, 2, 7, 40];

/// Returns `body` with each bone of its legs and each link of its chains a taper hanging from its
/// joint, as the generator grows them, instead of the block centred on the joint the hand-built
/// bodies have: half of a centred bone reaches back past its joint, into the ground or the torso,
/// whichever way a dead limb hangs.
pub fn hung(mut body: Body) -> Body {
    let all = roles(&body);
    for (part, role) in body.parts.iter_mut().zip(all) {
        if matches!(role, Role::Bone(..) | Role::Link(..)) {
            part.shape = ShapeKind::Taper;
        }
    }
    body
}

/// Returns the hand-built quadruped whose neck has `necks` links `length` long, its limbs hung.
pub fn quadruped(necks: usize, length: f32) -> Body {
    hung(quadruped_with(necks, length))
}

/// Returns the hand-built bodies, their limbs hung: two quadrupeds, one with a long neck, a biped, a
/// crawler, a snake, a jelly and a flyer.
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
        .map(|(i, b)| (format!("built {i}"), hung(b)))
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
