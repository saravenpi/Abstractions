//! Tests of the clumps and kinds of the blades: blades gather in clumps that lean one way, a clump is the same
//! from every tile, the same seed and place grow the same blades, the kinds thin out with the dryness of the
//! climate, and a tile stays under its triangle cap at the densest setting.

use std::collections::HashMap;

use bevy::prelude::*;

use super::clump::Clumps;
use super::fade::{ALL, ranks};
use super::ground::Ground;
use super::kind::{Kind, thickness};
use super::tests_tile::{turfed, view};
use super::tile::grow;
use super::tune::{BANDS, DENSE, TILE};
use crate::universe::hash::mix;
use crate::world::Biome;
use crate::world::scatter::zones::hold;

/// Returns the sprigs of a thousand hashes over the tile of `ground` whose clumps lean one way, not out like a
/// tussock, with the middle of the clump each falls in and its lean.
fn sprigs(clumps: &Clumps, ground: &Ground) -> Vec<(Vec2, Vec2)> {
    (0..1000u64)
        .filter_map(|n| {
            let h = mix(n.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let w = ground.corner + Vec2::new(n as f32 % 31.0 / 31.0, n as f32 / 1000.0) * TILE;
            let clump = clumps.nearest(w);
            let sprig = clumps.sprig(w, h).filter(|_| clump.kind != Kind::Tussock)?;
            Some((clump.centre, sprig.lean))
        })
        .collect()
}

/// The blades of a tile fall in far fewer clumps than there are blades, and the blades of one clump lean the
/// same way more than blades drawn at random would.
#[test]
fn clumps_exist() {
    let _book = hold();
    let terrain = view(&[0, 2, 5]);
    let (key, _, _) = turfed(&terrain).expect("a turfed tile");
    let ground = Ground::read(&terrain, key);
    let clumps = Clumps::of(&terrain, &ground);
    let mut by: HashMap<[u32; 2], Vec<Vec2>> = HashMap::new();
    for (centre, lean) in sprigs(&clumps, &ground) {
        by.entry([centre.x.to_bits(), centre.y.to_bits()])
            .or_default()
            .push(lean);
    }
    let blades: usize = by.values().map(Vec::len).sum();
    assert!(
        by.len() * 8 < blades,
        "{} clumps for {blades} blades",
        by.len()
    );
    let alike: Vec<f32> = by
        .values()
        .filter(|l| l.len() >= 2)
        .flat_map(|l| {
            l.windows(2)
                .map(|p| p[0].normalize_or_zero().dot(p[1].normalize_or_zero()))
        })
        .collect();
    let mean = alike.iter().sum::<f32>() / alike.len().max(1) as f32;
    assert!(mean > 0.5, "blades of one clump lean {mean} alike");
}

/// A clump near the border of two tiles is the same clump read from either tile.
#[test]
fn a_clump_is_the_same_from_every_tile() {
    let _book = hold();
    let terrain = view(&[0, 2, 5]);
    let (key, _, _) = turfed(&terrain).expect("a turfed tile");
    let (left, right) = (
        Ground::read(&terrain, key),
        Ground::read(&terrain, key + IVec2::X),
    );
    let (a, b) = (Clumps::of(&terrain, &left), Clumps::of(&terrain, &right));
    let border = (key.as_vec2() + Vec2::new(1.0, 0.5)) * TILE;
    for dz in [-1.0, 0.0, 1.0] {
        let w = border + Vec2::new(0.0, dz);
        assert_eq!(a.nearest(w).centre, b.nearest(w).centre, "at {w}");
        assert_eq!(a.nearest(w).facing, b.nearest(w).facing, "at {w}");
    }
}

/// Two views of the same planet grow the same blades on the same tile, root for root.
#[test]
fn the_same_seed_grows_the_same_blades() {
    let _book = hold();
    let (one, two) = (view(&[0, 2, 5]), view(&[0, 2, 5]));
    let (key, carpet, _) = turfed(&one).expect("a turfed tile");
    let first = grow((&one, &Ground::read(&one, key)), key, &carpet, ALL, &|_| {
        false
    })
    .0;
    let second = grow((&two, &Ground::read(&two, key)), key, &carpet, ALL, &|_| {
        false
    })
    .0;
    assert!(first.len() > 1000);
    assert_eq!(first.roots(), second.roots());
}

/// The blades thin out as the climate dries, at every temperature: the dry cool grove under the meadow under
/// the wet forest, the desert under the tropics; every biome grows some, and the water edge grows reeds.
#[test]
fn the_kinds_follow_the_rain() {
    let at = |b: Biome| thickness(b);
    assert!(at(Biome::Cherry) < at(Biome::Meadow) && at(Biome::Meadow) < at(Biome::Forest));
    assert!(at(Biome::Desert) < at(Biome::Tropical));
    assert!(at(Biome::Desert) < at(Biome::Cherry));
    for biome in [
        Biome::Meadow,
        Biome::Forest,
        Biome::Cherry,
        Biome::Desert,
        Biome::Taiga,
        Biome::Tropical,
    ] {
        assert!(at(biome) > 0.0, "{biome:?}");
        assert_eq!(Kind::of(biome, Some(0.4), 0.5), Kind::Reeds);
        assert_ne!(Kind::of(biome, None, 0.5), Kind::Reeds);
    }
    assert_eq!(Kind::of(Biome::Taiga, Some(20.0), 0.1), Kind::Moss);
    assert_eq!(Kind::of(Biome::Desert, Some(20.0), 0.9), Kind::Tussock);
}

/// At the densest setting the mesh of a band of a fully covered tile holds at most 12,800 triangles, the band
/// of the nearest blades all bent, and all the bands of a tile together at most 26,880.
#[test]
fn a_tile_stays_under_its_triangle_cap() {
    let _book = hold();
    let terrain = view(&[0, 2, 5]);
    let (key, carpet, _) = turfed(&terrain).expect("a turfed tile");
    let ground = Ground::read(&terrain, key);
    let mut total = 0;
    for band in 0..BANDS.len() {
        let (blades, _) = grow((&terrain, &ground), key, &carpet, ranks(band), &|_| false);
        let tris = blades
            .into_mesh()
            .and_then(|m| m.indices().map(|i| i.len() / 3))
            .unwrap_or(0);
        let held = (ranks(band).end - ranks(band).start) * TILE * TILE * DENSE;
        assert!(
            tris <= 12_800 && tris as f32 <= held * 5.0,
            "band {band}: {tris} triangles"
        );
        total += tris;
    }
    assert!(total <= 26_880, "{total} triangles in a tile");
}
