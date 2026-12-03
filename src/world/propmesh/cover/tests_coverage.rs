//! Checks that the leaves of the atlas are as full at every smaller level as at the finest, and that the near
//! and the far look of a plant agree on how they cut their leaves out.

use bevy::prelude::*;

use super::atlas::{Leaf, SIDE};
use super::bake::{LEVELS, maps};
use super::coverage::{CUTOFF, drawn, share, tiles};
use super::materials;
use crate::world::ground::GroundMaterial;
use crate::world::props::PropAssets;

/// Most the share of texels drawn of a leaf tile may stray from the finest level, besides one texel.
const STRAY: f32 = 0.04;

/// Returns where level `level` of a map of the atlas starts, in bytes.
fn start(level: usize) -> usize {
    (0..level).map(|l| 4 * (SIDE >> l) * (SIDE >> l)).sum()
}

/// Every leaf tile draws as many of its texels at every smaller level as at the finest, within a few percent
/// and one texel: no needle fades under the cutoff from afar, and no gap fills.
#[test]
fn every_level_keeps_the_leaves_of_the_finest() {
    let tint = &maps().tint;
    let finest = &tint[..start(1)];
    for level in 1..LEVELS as usize {
        let side = SIDE >> level;
        let texels = &tint[start(level)..start(level + 1)];
        for ((kind, near), far) in Leaf::ALL.iter().zip(tiles(SIDE)).zip(tiles(side)) {
            let (goal, got) = (share(finest, SIDE, near), share(texels, side, far));
            let slack = STRAY + 1.0 / (far[2] * far[2]) as f32;
            assert!(goal > 0.1, "{kind:?} draws {goal} at the finest level");
            assert!(
                (got - goal).abs() <= slack,
                "{kind:?} draws {got} at level {level} against {goal}"
            );
        }
    }
}

/// The finest level is cut clean: every texel of the leaf half is either drawn whole or clear.
#[test]
fn the_finest_level_is_cut_clean() {
    let finest = &maps().tint[..start(1)];
    let mut alphas = finest[2 * SIDE * SIDE..]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|t| t[3]);
    assert!(alphas.all(|a| a == 0 || a == 255));
    assert!(drawn(255) && !drawn(0));
}

/// The leaves of the near look are cut out at [`CUTOFF`] and never blended, and the wood of the near look and
/// the whole far look are opaque: no plant is drawn see-through at any distance.
#[test]
fn near_and_far_leaves_agree_on_the_cut() {
    let mut grounds = Assets::<GroundMaterial>::default();
    let mut images = Assets::<Image>::default();
    let assets = PropAssets::new(&mut grounds, &mut images);
    let (wood, leaf) = materials(&assets, Handle::default(), &mut images);
    let far = grounds
        .get(&assets.material)
        .expect("the far material is stored");
    assert_eq!(leaf.base.alpha_mode, AlphaMode::Mask(CUTOFF));
    assert_eq!(wood.base.alpha_mode, AlphaMode::Opaque);
    assert_eq!(far.base.alpha_mode, AlphaMode::Opaque);
    assert_eq!(leaf.base.base_color.alpha(), 1.0);
    assert_eq!(far.base.base_color.alpha(), 1.0);
}
