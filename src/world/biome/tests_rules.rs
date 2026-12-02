//! Tests of the tract rules on made-up places: the soft biome shares agree with the hard rule, the ground
//! colour moves smoothly through the climate, each class keeps to its own tracts, and the names are short.

use bevy::math::Vec2;

use super::tune::{ICE_WARM, TREE_WARM};
use super::{Biome, Blend, Locale, Tract, weigh};
use crate::climate::{self, Climate};
use crate::universe::PlanetClass;
use crate::world::surface::{Lines, Surface};

/// Returns a gentle place of a large planet at `temperature` kelvin and wetness `moisture`, whose summer is
/// 8 K warmer, its tree line far above it.
fn place(temperature: f32, moisture: f32) -> Locale {
    Locale {
        temperature,
        warm: temperature + 8.0,
        moisture,
        shadow: 0.0,
        inland: 0.3,
        height: 50.0,
        slope: 0.05,
        character: 0.0,
        lines: Lines {
            tree: 2000.0,
            rock: 2600.0,
            snow: 3000.0,
            band: 150.0,
        },
        sea: true,
        family: Biome::Meadow,
        blend: Blend::single(Tract::Grassland),
    }
}

/// Returns the blend of `l` on a world of seas and islands.
fn living(l: &Locale) -> Blend {
    let air = Climate {
        temperature: l.temperature,
        moisture: l.moisture,
        wind: Vec2::ZERO,
    };
    weigh(PlanetClass::Island, l, climate::shares(&air), [0.0, 0.0])
}

/// The soft shares sum to 1, and away from every border the biome of the hard rule holds all of the place.
#[test]
fn soft_shares_agree_with_the_hard_rule() {
    let heat_edges = [267.0, 286.0, 299.0];
    let wet_edges = [0.25, 0.3, 0.4];
    for step in 0..200 {
        let heat = 240.0 + step as f32 * 0.45;
        for wet in [0.0, 0.05, 0.12, 0.2, 0.35, 0.6, 1.0, 2.0] {
            let air = Climate {
                temperature: heat,
                moisture: wet,
                wind: Vec2::ZERO,
            };
            let shares = climate::shares(&air);
            assert!(
                (shares.iter().sum::<f32>() - 1.0).abs() < 1e-4,
                "{heat} K, {wet}"
            );
            let clear = heat_edges.iter().all(|e: &f32| (heat - e).abs() > 1.6)
                && wet_edges.iter().all(|e: &f32| (wet / e).ln().abs() > 0.21);
            let hard = climate::biome(&air, 0.0);
            let held = shares[Biome::ALL.iter().position(|b| *b == hard).unwrap()];
            assert!(
                !clear || held > 0.999,
                "{hard:?} holds {held} at {heat} K, {wet}"
            );
        }
    }
}

/// Through the whole span of heat and wetness of a living world, a small step of the climate moves the
/// colour of the open ground by little: the borders between tracts are gradients, never lines.
#[test]
fn ground_colour_moves_smoothly() {
    let jump = |a: [f32; 3], b: [f32; 3]| (0..3).map(|k| (a[k] - b[k]).abs()).fold(0.0, f32::max);
    let colour = |heat: f32, wet: f32| living(&place(heat, wet)).mix(|l| l.ground);
    for wet in [0.05, 0.2, 0.3, 0.45, 0.8, 1.2, 1.8] {
        let mut last = colour(245.0, wet);
        for step in 1..1600 {
            let now = colour(245.0 + step as f32 * 0.05, wet);
            assert!(
                jump(last, now) < 0.05,
                "{} K, wetness {wet}",
                245.0 + step as f32 * 0.05
            );
            last = now;
        }
    }
    for heat in [262.0, 275.0, 284.0, 292.0, 300.5, 306.0] {
        let mut last = colour(heat, 0.0);
        for step in 1..1000 {
            let now = colour(heat, step as f32 * 0.002);
            assert!(
                jump(last, now) < 0.05,
                "{heat} K, wetness {}",
                step as f32 * 0.002
            );
            last = now;
        }
    }
}

/// A living world holds many tracts across its climates: at least 10 tracts lead somewhere on a grid of
/// heat and wetness, and the cold end has no trees.
#[test]
fn a_living_world_spans_many_tracts() {
    let mut seen = Vec::new();
    for step in 0..60 {
        for wet in [0.02, 0.1, 0.2, 0.3, 0.5, 0.8, 1.2, 1.8] {
            let main = living(&place(250.0 + step as f32, wet)).main();
            if !seen.contains(&main) {
                seen.push(main);
            }
        }
    }
    assert!(seen.len() >= 10, "{seen:?}");
    let arctic = living(&Locale {
        warm: ICE_WARM + 6.0,
        ..place(258.0, 0.6)
    });
    assert_eq!(arctic.main(), Tract::Tundra);
    let boreal = living(&Locale {
        warm: TREE_WARM + 6.0,
        ..place(264.0, 0.6)
    });
    assert_eq!(boreal.main(), Tract::BorealForest);
}

/// A world without air holds only dust, dark basin floors and highlands; a molten world ash and lava; an ice
/// world ice and its thawed edges; a world with no ground its cloud deck: never a forest or a beach.
#[test]
fn barren_worlds_keep_barren_tracts() {
    let kinds = [
        (
            PlanetClass::Barren,
            vec![Tract::DustPlain, Tract::DarkPlain, Tract::Highland],
        ),
        (PlanetClass::Lava, vec![Tract::AshPlain, Tract::LavaField]),
        (
            PlanetClass::Ice,
            vec![Tract::IceSheet, Tract::BlueIce, Tract::Tundra],
        ),
        (PlanetClass::GasGiant, vec![Tract::CloudDeck]),
    ];
    for (class, allowed) in kinds {
        for tract in held(class) {
            assert!(allowed.contains(&tract), "{class:?}: {tract:?}");
        }
    }
}

/// Returns every tract that holds a share at some dry place of a planet of `class`, low and high, flat and
/// steep, over an impact basin under a volcano.
fn held(class: PlanetClass) -> Vec<Tract> {
    let heights = [-900.0, -50.0, 0.0, 30.0, 400.0, 1500.0, 3000.0];
    let grounds = [(0.0, -1.0), (0.3, 0.0), (0.9, 1.0)];
    let places = heights.into_iter().flat_map(|height| {
        grounds.map(|(slope, character)| Locale {
            height,
            slope,
            character,
            sea: false,
            ..place(220.0, 0.0)
        })
    });
    let mut out = Vec::new();
    for l in places {
        let blend = weigh(class, &l, [0.0, 0.0, 0.0, 1.0, 0.0, 0.0], [0.3, -900.0]);
        let weighed = blend.tracts.into_iter().zip(blend.shares);
        out.extend(weighed.filter(|(_, s)| *s > 0.0).map(|(t, _)| t));
    }
    out
}

/// Every tract has its own name, of at most two words and 14 letters, and the surface names the place
/// before the climate: water, a beach, a sea cliff, bare rock, a glacier.
#[test]
fn names_are_short_and_surfaces_name_first() {
    for (k, tract) in Tract::ALL.iter().enumerate() {
        let name = tract.name();
        assert!(name.len() <= 14 && name.split(' ').count() <= 2, "{name}");
        assert!(Tract::ALL[..k].iter().all(|t| t.name() != name), "{name}");
        assert_eq!(*tract as usize, k);
    }
    let shore = Locale {
        height: 1.0,
        inland: 0.0,
        ..place(290.0, 0.6)
    };
    assert_eq!(shore.tract_on(Surface::Sand), Tract::Beach);
    assert_eq!(shore.tract_on(Surface::Rock), Tract::SeaCliff);
    assert_eq!(shore.tract_on(Surface::Water), Tract::Sea);
    assert_eq!(place(290.0, 0.6).tract_on(Surface::Rock), Tract::BareRock);
    assert_eq!(place(290.0, 0.6).tract_on(Surface::Snow), Tract::Glacier);
}
