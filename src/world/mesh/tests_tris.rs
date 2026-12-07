//! Tests of the terrain triangles.

use super::super::lod::Lod;
use super::super::style::{SEA_DROP, Style};
use crate::universe::{PlanetClass, PlanetRecord};
use crate::world::SEA_LEVEL;
use crate::world::lands::Lands;

/// A coarse mesh draws its flat sea `SEA_DROP` under the sea level, and none at all on a dry planet of
/// any class, whose low ground it draws as it is.
#[test]
fn a_coarse_mesh_has_a_sea_only_where_the_planet_has_one() {
    for class in PlanetClass::ALL {
        let lands = |ocean: f64| {
            Lands::of(&PlanetRecord {
                class,
                ocean,
                ..PlanetRecord::TEMPERATE
            })
        };
        assert_eq!(Style::coarse(8.0, lands(0.4)).floor, SEA_LEVEL - SEA_DROP);
        assert_eq!(Style::coarse(8.0, lands(0.0)).floor, f32::NEG_INFINITY);
        assert_eq!(Style::detail(lands(0.4)).floor, f32::NEG_INFINITY);
    }
}

/// Only the finest level of a detail chunk draws the bare sea bed. The middle and the far level keep the
/// look of a detail chunk and draw the flat sea in, as the distant level and the coarse nodes do, so no
/// chunk shows a bare bed where the near sea does not reach. A dry planet has no sea to draw in.
#[test]
fn only_the_finest_chunk_draws_the_bare_sea_bed() {
    let lands = |ocean: f64| {
        Lands::of(&PlanetRecord {
            ocean,
            ..PlanetRecord::TEMPERATE
        })
    };
    let (wet, dry) = (lands(0.4), lands(0.0));
    assert_eq!(Style::chunk(Lod::Near, 2.0, wet), Style::detail(wet));
    for (lod, cell) in [(Lod::Mid, 4.0), (Lod::Far, 8.0)] {
        let style = Style::chunk(lod, cell, wet);
        assert_eq!(style.floor, SEA_LEVEL - SEA_DROP);
        let bare = Style {
            floor: f32::NEG_INFINITY,
            ..style
        };
        assert_eq!(bare, Style::detail(wet));
        assert_eq!(Style::chunk(lod, cell, dry), Style::detail(dry));
    }
    assert_eq!(
        Style::chunk(Lod::Distant, 8.0, wet),
        Style::coarse(8.0, wet)
    );
}
