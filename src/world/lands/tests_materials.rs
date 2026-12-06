//! Tests of the shares of ground material: they follow the strata the colour lays, rock on a face, sand on a
//! beach and the soaked foot of it, and stay shares whatever the height and the slope.

use super::Lands;
use super::colour::Reading;
use super::tests::{GROUND, lands};
use crate::universe::PlanetClass::{Desert, Island};
use crate::world::SEA_LEVEL;
use crate::world::biome::{Biome, Blend, Locale, Tract};
use crate::world::surface::{Lines, Surface};

/// Climatic lines of a mountain place: trees to 400 m, rock from 600 m, snow from 900 m, faded over 150 m.
const LINES: Lines = Lines {
    tree: 400.0,
    rock: 600.0,
    snow: 900.0,
    band: 150.0,
};

/// Returns a grassland place by the sea whose ground rises `crag` over a region grid step.
fn place(crag: f32) -> Locale {
    Locale {
        temperature: 283.0,
        warm: 290.0,
        moisture: 0.8,
        shadow: 0.0,
        inland: 0.3,
        height: 300.0,
        slope: crag,
        character: 0.0,
        lines: LINES,
        sea: true,
        family: Biome::Meadow,
        blend: Blend::single(Tract::Grassland),
    }
}

/// Returns the shares of `home` at `height` rising `slope` at `locale`.
fn shares(home: Lands, (height, slope): (f32, f32), locale: Option<&Locale>) -> [f32; 4] {
    home.shares(
        Reading { height, slope },
        [Biome::Meadow; 2],
        (locale, None),
    )
}

/// A cliff is rock, a low flat meadow is open ground, a summit holds snow and the foot of a beach is soaked.
#[test]
fn shares_follow_the_strata() {
    let home = lands(Island, 0.6);
    let at = place(0.1);
    let cliff = shares(home, (300.0, 3.0), Some(&at));
    assert!(cliff[0] > 0.95, "a cliff is rock: {cliff:?}");
    let meadow = shares(home, (60.0, 0.05), Some(&at));
    assert!(
        meadow.iter().all(|s| s.abs() < 0.05),
        "a meadow is open ground: {meadow:?}"
    );
    let summit = shares(home, (1400.0, 0.1), Some(&at));
    assert!(summit[2] > 0.9, "a flat summit holds snow: {summit:?}");
    let swash = shares(home, (SEA_LEVEL + 0.2, 0.02), Some(&at));
    assert!(
        swash[2] < -0.5,
        "the sea soaks the foot of a beach: {swash:?}"
    );
}

/// A place with no locale takes all of the material of its hard surface: desert sand 20 metres up, under
/// the tuned rock line of 38 metres.
#[test]
fn a_surface_without_strata_is_one_material() {
    let desert = lands(Desert, 0.0);
    let reading = Reading {
        height: SEA_LEVEL + 20.0,
        slope: 0.05,
    };
    let biomes = [Biome::Desert; 2];
    let surface = desert.colour(reading, biomes, None, None).1;
    let sand = desert.shares(reading, biomes, (None, None));
    assert_eq!(surface, Surface::Sand);
    assert_eq!(sand, [0.0, 0.0, 0.0, 1.0]);
}

/// Rock, scree, snow and sand never take more than the whole ground, nor less than none, and only the
/// soaked foot of a beach reads below zero in the snow share.
#[test]
fn shares_stay_shares() {
    let home = lands(Island, 0.6);
    for crag in [0.0, 0.5, 1.0] {
        let at = place(crag);
        for (height, slope) in GROUND
            .into_iter()
            .chain([(650.0, 0.7), (950.0, 0.3), (1200.0, 1.2)])
        {
            let [rock, scree, snow, sand] = shares(home, (height, slope), Some(&at));
            let laid = rock + scree + snow.max(0.0) + sand;
            assert!((0.0..=1.0001).contains(&laid), "{height} m {slope}: {laid}");
            assert!(rock >= 0.0 && scree >= 0.0 && sand >= 0.0);
            assert!(snow >= -1.0 && (snow >= 0.0 || height < SEA_LEVEL + 1.0));
        }
    }
}
