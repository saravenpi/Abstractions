//! Tests of the locale on whole planets the size of the Earth: a living world holds many tracts, the lee of
//! a range is drier, the tree line falls towards the poles, airless worlds keep airless tracts, and the same
//! seed gives the same tracts.

use bevy::math::{DVec3, Vec2};

use super::Globe;
use super::survey::spread;
use crate::climate::Spot;
use crate::universe::{PlanetClass, PlanetRecord, Water};
use crate::world::Tract;
use crate::world::lands::Reading;

/// Sea level radius of the test planets in metres: the Earth's.
const RADIUS: f64 = 6.371e6;

/// Returns a living world of seas and land the size of the Earth, turning once a day, of `seed`.
fn earth(seed: u64) -> Globe {
    Globe::new(seed, RADIUS, 9.81).with_record(PlanetRecord::TEMPERATE)
}

/// Returns a flat place at sea level, halfway inland, in unit direction `dir`.
fn level(dir: DVec3) -> Spot {
    Spot {
        dir,
        altitude: 0.0,
        inland: 0.5,
        slope: Vec2::ZERO,
    }
}

/// A living world the size of the Earth holds at least 6 tracts each covering at least 1 percent of its
/// land, on each of three seeds, and no tract covers more than 60 percent of it.
#[test]
fn a_living_world_holds_many_tracts() {
    for seed in [1, 5, 42] {
        let survey = earth(seed).survey(2500);
        let wide = survey.iter().filter(|(_, share)| *share >= 0.01).count();
        assert!(wide >= 6, "seed {seed}: {survey:?}");
        assert!(survey[0].1 < 0.6, "seed {seed}: {survey:?}");
    }
}

/// No tract covers more than two fifths of the land of a world like the Earth, on seeds 1, 7 and 42:
/// the steppe keeps to its dry band and the land stays varied.
#[test]
fn no_tract_covers_most_of_the_land() {
    let surveys: Vec<(u64, Vec<(Tract, f32)>)> = [1, 7, 42]
        .into_iter()
        .map(|seed| (seed, earth(seed).survey(2500)))
        .collect();
    for (seed, survey) in &surveys {
        println!("SURVEY seed {seed}: {survey:?}");
    }
    for (seed, survey) in &surveys {
        for (tract, share) in survey {
            assert!(
                *share <= 0.4,
                "seed {seed}: {tract:?} covers {share}: {survey:?}"
            );
        }
    }
}

/// Where a range stands upwind the air has rained out: on three seeds some land lies in a deep rain shadow,
/// and there the wetness is under half of what the climate alone gives.
#[test]
fn the_lee_of_a_range_is_dry() {
    let mut shadowed = 0;
    for seed in [1, 5, 42] {
        let globe = earth(seed);
        for dir in spread(3000) {
            let (height, spot) = globe.glance(dir);
            let locale = globe.locale_at(dir, &spot, Reading::glanced(height, &spot));
            if height > 0.0 && locale.shadow > 0.7 {
                let air = crate::climate::at(globe.setting(), &spot, 0.25);
                assert!(locale.moisture < 0.5 * air.moisture.max(1e-6), "{dir}");
                shadowed += 1;
            }
        }
    }
    assert!(shadowed >= 5, "{shadowed} places in a deep rain shadow");
}

/// The tree line stands as high from the equator to 30 degrees, within 600 m, then falls towards the poles:
/// lower at 50 degrees than at 30, lower again at 70, as on the Earth, <https://en.wikipedia.org/wiki/Tree_line>.
#[test]
fn the_tree_line_falls_with_latitude() {
    let globe = earth(7);
    let tree = |lat: f64| {
        let r = lat.to_radians();
        let dir = DVec3::new(r.cos(), r.sin(), 0.0);
        let spot = level(dir);
        let reading = Reading {
            height: 0.0,
            slope: 0.0,
        };
        globe.locale_at(dir, &spot, reading).lines.tree
    };
    let (equator, thirty, fifty, seventy) = (tree(0.0), tree(30.0), tree(50.0), tree(70.0));
    assert!((equator - thirty).abs() < 600.0, "{equator} m, {thirty} m");
    assert!(fifty < thirty - 300.0, "{thirty} m, {fifty} m");
    assert!(seventy < fifty - 300.0, "{fifty} m, {seventy} m");
    assert!(equator > 2000.0, "{equator} m");
}

/// A world without air the size of the Earth holds only dust, dark basin floors, highlands, rock and its
/// glaciers turned to rock: no forest, no beach, no sea.
#[test]
fn an_airless_world_keeps_airless_tracts() {
    let record = PlanetRecord {
        class: PlanetClass::Barren,
        pressure: 0.0,
        ocean: 0.0,
        water: Water::None,
        temperature: 250.0,
        ..PlanetRecord::TEMPERATE
    };
    let globe = Globe::new(3, RADIUS, 1.6).with_record(record);
    let allowed = [
        Tract::DustPlain,
        Tract::DarkPlain,
        Tract::Highland,
        Tract::BareRock,
    ];
    for (tract, share) in globe.survey(1200) {
        assert!(allowed.contains(&tract), "{tract:?} covers {share}");
    }
}

/// The same seed gives the same tracts bit for bit, read in another order on another thread, whatever the
/// lattice memory of the first thread held.
#[test]
fn the_same_seed_gives_the_same_tracts() {
    let dirs: Vec<DVec3> = spread(600).collect();
    let read = |globe: &Globe, dirs: &[DVec3]| -> Vec<Option<Tract>> {
        dirs.iter().map(|d| globe.tract_seen(*d)).collect()
    };
    let first = read(&earth(9), &dirs);
    let turned: Vec<DVec3> = dirs.iter().rev().copied().collect();
    let other = std::thread::spawn(move || read(&earth(9), &turned));
    let mut second = other.join().expect("the thread reads the tracts");
    second.reverse();
    assert_eq!(first, second);
}
