//! Checks that every bark tiles, that every leaf tile is part leaf and part clear, that the atlas hands back
//! what its layout says, and that the baked maps have every level.

use super::atlas::{Bark, Leaf, SIDE, Spot, bark_v, centre, spot, tile};
use super::bake::{LEVELS, maps};
use super::leafage::leaf;
use super::relief::bark;

/// Each bark is the same at both ends of its repeat and on both sides of its seam, stays from 0 to 1 and is
/// not flat.
#[test]
fn every_bark_tiles_and_has_relief() {
    for kind in Bark::ALL {
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for i in 0..64 {
            let t = (i as f32 + 0.37) / 64.0;
            let ends = (bark(kind, 0.0, t) - bark(kind, 1.0, t)).abs();
            let seam = (bark(kind, t, 0.0) - bark(kind, t, 1.0)).abs();
            assert!(
                ends < 1e-3 && seam < 1e-3,
                "{kind:?} breaks at {t}: {ends} {seam}"
            );
            let here = bark(kind, t, (t * 7.3).fract());
            assert!((0.0..=1.0).contains(&here), "{kind:?} is {here}");
            (low, high) = (low.min(here), high.max(here));
        }
        assert!(high - low > 0.05, "{kind:?} is flat: {low} to {high}");
    }
}

/// Every cut-out tile shows leaf on part of it and nothing on the rest, with nothing along its edges, and
/// the plain tile is whole.
#[test]
fn leaf_tiles_are_cut_out() {
    for kind in Leaf::ALL {
        let spots = (0..64 * 64).map(|i| ((i % 64) as f32 + 0.5, (i / 64) as f32 + 0.5));
        let covered = spots
            .filter(|(x, y)| leaf(kind, x / 64.0, y / 64.0).is_some())
            .count();
        let share = covered as f32 / 4096.0;
        if kind == Leaf::Plain {
            assert_eq!(covered, 4096);
            continue;
        }
        assert!((0.05..0.8).contains(&share), "{kind:?} covers {share}");
        for i in 0..64 {
            let t = (i as f32 + 0.5) / 64.0;
            assert!(leaf(kind, t, 0.002).is_none(), "{kind:?} touches an edge");
            assert!(leaf(kind, t, 0.998).is_none(), "{kind:?} touches an edge");
        }
    }
}

/// The middle of the tile of a leaf shows that leaf, and a bark is read inside its own band all the way round.
#[test]
fn the_atlas_hands_back_its_layout() {
    for kind in Leaf::ALL {
        let [u, v] = centre(kind);
        assert!(matches!(spot(u, v), Spot::Leaf(found, ..) if found == kind));
        let [u0, v0, u1, v1] = tile(kind);
        assert!(u0 < u1 && v0 < v1 && v0 >= 0.5 && v1 <= 1.0);
    }
    for kind in Bark::ALL {
        for turn in [0.0, 0.3, 1.0] {
            let found = spot(0.4, bark_v(kind, turn));
            assert!(
                matches!(found, Spot::Bark(band, ..) if band == kind),
                "{kind:?} at {turn}"
            );
        }
    }
}

/// The maps hold every level of the atlas, the tint is clear somewhere and opaque over the barks, and the
/// normals of the first texel of a bark are unit vectors.
#[test]
fn the_maps_hold_every_level() {
    let maps = maps();
    let bytes: usize = (0..LEVELS)
        .map(|level| 4 * (SIDE >> level) * (SIDE >> level))
        .sum();
    assert_eq!(maps.tint.len(), bytes);
    assert_eq!(maps.normal.len(), bytes);
    assert_eq!(maps.rough.len(), bytes);
    let finest = &maps.tint[..4 * SIDE * SIDE];
    assert!(
        finest[..2 * SIDE * SIDE]
            .as_chunks::<4>()
            .0
            .iter()
            .all(|t| t[3] == 255)
    );
    assert!(
        finest[2 * SIDE * SIDE..]
            .as_chunks::<4>()
            .0
            .iter()
            .any(|t| t[3] == 0)
    );
    let n = [0, 1, 2].map(|c| f32::from(maps.normal[c]) / 127.5 - 1.0);
    let length = n.iter().map(|c| c * c).sum::<f32>().sqrt();
    assert!((length - 1.0).abs() < 0.03, "normal of length {length}");
}
