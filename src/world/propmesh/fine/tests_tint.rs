//! Checks the colours inside one tree: a crown cooler inside than out, an autumn that reddens the sunlit
//! side first, and the bark of an old tree greyer than that of a young one.

use bevy::prelude::*;

use super::grower::Grower;
use super::recipe::of_look;
use super::rig::tree;
use crate::world::propmesh::grown::bark;

/// Returns the red against the green of linear colour `c`.
fn redness(c: [f32; 3]) -> f32 {
    c[0] / c[1].max(1e-4)
}

/// Returns a grower of a dense grown tree whose leaves turn to `blush` in autumn.
fn grower(blush: Option<[f32; 3]>) -> Grower {
    let look = tree(16.0, true, 1);
    let recipe = of_look(&look).expect("a tree has a near look");
    Grower::new(super::recipe::Recipe {
        leaves: Some([0.3, 0.15, 0.02]),
        blush,
        ..recipe
    })
}

/// In autumn, a leaf on top of the crown is redder than one under it and one deep inside; out of autumn the
/// top and the underside are as red as each other within the jitter of a leaf.
#[test]
fn autumn_reddens_the_sunlit_side_first() {
    let g = grower(Some([0.33, 0.04, 0.01]));
    let reach = g.recipe.reach;
    let (top, under, inside) = (Vec3::Y * reach, Vec3::NEG_Y * reach, Vec3::X * 0.05);
    let mean = |off: Vec3, g: &Grower| {
        (0..40)
            .map(|i| redness(g.tint(i, g.heart + off)))
            .sum::<f32>()
            / 40.0
    };
    assert!(
        mean(top, &g) > 1.5 * mean(under, &g),
        "top against underside"
    );
    assert!(mean(top, &g) > 1.5 * mean(inside, &g), "top against inside");
    let green = grower(None);
    let ratio = mean(top, &green) / mean(under, &green);
    assert!((0.85..1.18).contains(&ratio), "out of autumn {ratio}");
}

/// A leaf on the outside of a crown is warmer, more red against blue, than one at its heart.
#[test]
fn crowns_are_cooler_inside() {
    let g = grower(None);
    let warmth = |c: [f32; 3]| c[0] / c[2].max(1e-4);
    let out = Vec3::X * g.recipe.reach;
    let mean = |off: Vec3| {
        (0..40)
            .map(|i| warmth(g.tint(i, g.heart + off)))
            .sum::<f32>()
            / 40.0
    };
    assert!(mean(out) > 1.08 * mean(Vec3::ZERO), "outside against heart");
}

/// The bark of an old tree is greyer, nearer its own luminance, than that of a young one of its species.
#[test]
fn old_bark_is_greyer() {
    let look = tree(16.0, true, 1);
    let spread = |c: [f32; 3]| c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2]);
    let (young, old) = (bark(&look.dials, 0), bark(&look.dials, 2));
    assert!(
        spread(old) < 0.8 * spread(young),
        "{old:?} against {young:?}"
    );
}
