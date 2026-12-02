//! Tests of the forest field: no forest where trees cannot stand, dense forest in a mild wet place of a lush
//! world, and forests spread over a lush planet with trees but on no planet without them.

use super::forest::{Site, forest};
use super::woods::canopy_shade;
use super::zones::{hold, lush, spread};
use super::*;
use crate::life::flora::fixture::garden;

/// A mild wet place of a lush planet, deep in a forest region, far from home.
const MILD: Site = Site {
    temperature: 288.0,
    moisture: 0.8,
    rise: 30.0,
    slope: 0.1,
    soil: 1.0,
    lush: 0.9,
    noise: [0.8, 0.5],
    home: f32::INFINITY,
    room: [1.0, 1.0],
};

/// Returns places like [`MILD`] but frozen, scorched, dry, steep, on the shore, barren, by the home base and
/// in a tract that holds no forest.
fn bare() -> [Site; 8] {
    let mut all = [MILD; 8];
    all[0].temperature = 240.0;
    all[1].temperature = 330.0;
    all[2].moisture = 0.05;
    all[3].slope = 1.2;
    all[4].rise = 0.2;
    all[5].soil = 0.0;
    all[6].home = 30.0;
    all[7].room = [0.0, 1.0];
    all
}

/// The field holds no forest in frozen, dry or scorched air, on steep ground, on the shore, by the home base
/// or in a tract without forest, and a dense one in a mild wet place of a lush world; no lone tree stands by
/// the base, nor where the tract keeps none.
#[test]
fn the_field_follows_climate_ground_and_home() {
    assert!(forest(&MILD).density > 0.6, "{:?}", forest(&MILD));
    for site in bare() {
        assert_eq!(forest(&site).density, 0.0, "{site:?}");
    }
    let near_home = Site { home: 10.0, ..MILD };
    assert_eq!(forest(&near_home).trees, 0.0);
    let treeless = Site {
        room: [0.0, 0.0],
        ..MILD
    };
    assert_eq!(forest(&treeless).trees, 0.0);
    let open = Site {
        noise: [-1.0, 0.5],
        ..MILD
    };
    assert!(forest(&MILD).trees > 2.0 * forest(&open).trees);
}

/// A dead planet and a planet without trees have no forest anywhere; a lush planet with trees has dense
/// forests and open land.
#[test]
fn forests_grow_only_where_trees_do() {
    let _book = hold();
    for life in [None, Some(garden(9, &[2, 5], vec![]))] {
        for tile in spread(&lush(9.81, life)).iter().take(40) {
            assert_eq!(canopy_shade(&tile.terrain, chunk_center(tile.coord)), 0.0);
        }
    }
    let shades: Vec<f32> = spread(&lush(9.81, Some(garden(9, &[0, 2], vec![]))))
        .iter()
        .map(|t| canopy_shade(&t.terrain, chunk_center(t.coord)))
        .collect();
    let wooded = shades.iter().filter(|&&s| s > 0.2).count();
    let most = shades.iter().copied().fold(0.0, f32::max);
    assert!(most > 0.5, "{shades:?}");
    assert!(
        wooded * 10 >= shades.len() && wooded < shades.len(),
        "{wooded} of {}",
        shades.len()
    );
}
