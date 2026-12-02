//! Tests of the strata over the open ground: steep ground is rock, the foot of a crag is scree, snow lies
//! on flats and not on faces, and no height, slope or tract border makes the colour jump.

use bevy::math::Vec3;

use super::Lands;
use super::colour::Reading;
use super::strata::rock_share;
use super::tests::lands;
use crate::universe::PlanetClass::{Desert, Island};
use crate::world::biome::{Biome, Blend, Locale, Tract};
use crate::world::surface::{Lines, Surface};

/// Climatic lines of a mountain place on a planet of real size: trees to 400 m, rock from 600 m, snow
/// from 900 m, faded over 150 m.
const LINES: Lines = Lines {
    tree: 400.0,
    rock: 600.0,
    snow: 900.0,
    band: 150.0,
};

/// Most a channel of the sRGB colour may move for one metre of height or one hundredth of slope.
const STEP: f32 = 0.02;

/// Returns a grassland place whose ground rises `crag` over a region grid step.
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

/// Returns the colour of the ground of `home` at `height` rising `slope` at `locale`.
fn colour(home: Lands, (height, slope): (f32, f32), locale: &Locale) -> Vec3 {
    let reading = Reading { height, slope };
    Vec3::from(
        home.colour(reading, [Biome::Meadow; 2], Some(locale), None)
            .0,
    )
}

/// Steep ground is all rock and flat low ground none, whatever its height under the rock line.
#[test]
fn steep_ground_is_rock() {
    let home = lands(Island, 0.6);
    let at = |height: f32, slope: f32| {
        let reading = Reading { height, slope };
        home.strata(reading, Surface::Grass, (&place(0.1), Biome::Meadow, LINES))
            .expect("land")
    };
    assert_eq!(at(200.0, 2.5).rock, 1.0);
    assert_eq!(at(200.0, 0.1).rock, 0.0);
    assert_eq!(at(200.0, 0.1).open, Surface::Grass);
    assert!(at(LINES.rock + 200.0, 0.1).rock > 0.99);
    assert!((rock_share(1.0) - 0.5).abs() < 1.0e-6);
}

/// Ground at the angle of repose under nearby crags is mostly scree; the same slope on a gentle hill far
/// under the rock line is none, and a face steep enough for rock holds no scree.
#[test]
fn the_foot_of_a_crag_is_scree() {
    let home = lands(Island, 0.6);
    let scree = |crag: f32, slope: f32| {
        let reading = Reading {
            height: 200.0,
            slope,
        };
        let strata = home.strata(
            reading,
            Surface::Grass,
            (&place(crag), Biome::Meadow, LINES),
        );
        strata.expect("land").scree
    };
    assert!(scree(1.0, 0.67) > 0.6, "{}", scree(1.0, 0.67));
    assert_eq!(scree(0.1, 0.67), 0.0);
    assert_eq!(scree(1.0, 2.0), 0.0);
}

/// Near the snow line a ledge keeps more snow than a slope, and a face keeps none.
#[test]
fn snow_lies_on_flats_and_slides_off_faces() {
    let home = lands(Island, 0.6);
    let snow = |slope: f32| {
        let reading = Reading {
            height: LINES.snow,
            slope,
        };
        let strata = home.strata(reading, Surface::Rock, (&place(0.5), Biome::Meadow, LINES));
        strata.expect("land").snow
    };
    assert!(snow(0.05) > snow(0.6), "{} {}", snow(0.05), snow(0.6));
    assert_eq!(snow(1.6), 0.0);
    let hot = lands(Desert, 0.0);
    let reading = Reading {
        height: LINES.snow + 300.0,
        slope: 0.0,
    };
    let dry = hot.strata(reading, Surface::Rock, (&place(0.5), Biome::Desert, LINES));
    assert_eq!(dry.expect("land").snow, 0.0);
}

/// From the valley to the summit and from flat to a cliff, no metre of height and no hundredth of slope
/// moves the colour by more than [`STEP`]: the rock and snow lines are gradients, not edges.
#[test]
fn no_line_makes_the_colour_jump() {
    let home = lands(Island, 0.6);
    let locale = place(0.5);
    for slope in [0.0, 0.3, 0.7] {
        let heights = (300..1200).map(|h| h as f32);
        let colours: Vec<Vec3> = heights.map(|h| colour(home, (h, slope), &locale)).collect();
        for pair in colours.windows(2) {
            assert!((pair[1] - pair[0]).abs().max_element() <= STEP, "{pair:?}");
        }
    }
    let slopes: Vec<Vec3> = (0..300)
        .map(|k| colour(home, (500.0, k as f32 * 0.01), &locale))
        .collect();
    for pair in slopes.windows(2) {
        assert!((pair[1] - pair[0]).abs().max_element() <= STEP, "{pair:?}");
    }
}

/// Across a border between forest and grassland the weights move a hundredth at a time, and the colour
/// of the open ground moves by no more than [`STEP`] at each.
#[test]
fn no_tract_border_makes_the_colour_jump() {
    let index = |tract: Tract| Tract::ALL.iter().position(|t| *t == tract).unwrap_or(0);
    let mut last: Option<Vec3> = None;
    for k in 0..=100 {
        let mut weights = [0.0; Tract::ALL.len()];
        weights[index(Tract::Forest)] = 1.0 - k as f32 * 0.01;
        weights[index(Tract::Grassland)] = k as f32 * 0.01;
        let locale = Locale {
            blend: Blend::of(&weights, Tract::Grassland),
            ..place(0.1)
        };
        let now = colour(lands(Island, 0.6), (100.0, 0.1), &locale);
        if let Some(before) = last {
            assert!((now - before).abs().max_element() <= STEP, "{k}");
        }
        last = Some(now);
    }
}

/// The sea soaks the foot of a beach and leaves the ground a metre and more above it dry.
#[test]
fn the_sea_soaks_the_foot_of_a_beach() {
    let home = lands(Island, 0.6);
    let wet = |height: f32| {
        let reading = Reading { height, slope: 0.0 };
        let strata = home.strata(reading, Surface::Sand, (&place(0.0), Biome::Meadow, LINES));
        strata.expect("land").wet
    };
    assert!(wet(0.1) > 0.9);
    assert_eq!(wet(1.5), 0.0);
}
