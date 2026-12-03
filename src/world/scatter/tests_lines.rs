//! Tests of what the climate lines and the tracts let grow: on a planet large enough for plates a plant
//! reads the ground as it is painted, the tracts keep closed forest, open woods or no tree at all, and trees
//! stop at the tree line.

use std::sync::Arc;

use super::ctx::Ctx;
use super::relief::Relief;
use super::tile::Tile;
use super::tracts::{below, room};
use super::*;
use crate::universe::PlanetRecord;
use crate::world::globe::{Face, Globe};
use crate::world::{Lines, Tract};

/// Sea level radius in metres of the test planet: the Earth's, so its lines come from its climate.
const RADIUS: f64 = 6.371e6;

/// Metres above the sea of the flat ground the scatter reads in the test: over the old 38 m rock height and
/// 56 m snow line, far under the climate lines of the equator.
const PLAIN: f32 = 200.0;

/// A flat plain 200 m above the sea at the equator of a world like the Earth is grass or sand to the
/// scatter, as the ground there is painted, and not the rock or snow of the old tuned heights.
#[test]
fn plants_read_the_ground_as_it_is_painted() {
    let globe = Arc::new(Globe::new(7, RADIUS, 9.81).with_record(PlanetRecord::TEMPERATE));
    let tile = Tile::new(&globe, Face::PosX, IVec2::ZERO);
    let centre = chunk_center(tile.coord);
    let lines = tile.terrain.climate_lines(centre.x, centre.y);
    let lines = lines.expect("a planet with plates has climate lines");
    assert!(lines.rock > PLAIN + 300.0, "{lines:?}");
    let heights = vec![vec![PLAIN; 33]; 33];
    let ctx = Ctx::new(
        &tile.terrain,
        tile.coord,
        Some(Relief::new(tile.coord, &heights)),
    );
    let at = ctx.look(ctx.center).expect("dry ground");
    assert!(
        !matches!(at.surface, Surface::Snow | Surface::Rock),
        "{:?} at {PLAIN} m under {lines:?}",
        at.surface
    );
}

/// The forest tracts keep their forest whole, the woodland half of it, the savanna less and the steppe less
/// again, with lone trees; tundra and alpine meadow keep no tree at all.
#[test]
fn tracts_keep_their_forests() {
    let forest = |t: Tract| room(t)[0];
    for wooded in [Tract::Rainforest, Tract::Forest, Tract::BorealForest] {
        assert_eq!(room(wooded), [1.0, 1.0], "{wooded:?}");
    }
    assert!(forest(Tract::Woodland) < 1.0);
    assert!(forest(Tract::Savanna) < forest(Tract::Woodland));
    assert!(forest(Tract::Steppe) < forest(Tract::Savanna));
    assert!(room(Tract::Steppe)[1] > 0.0, "the steppe keeps lone trees");
    for bare in [Tract::Tundra, Tract::AlpineMeadow] {
        assert_eq!(room(bare), [0.0, 0.0], "{bare:?}");
    }
}

/// Trees stand whole below the alpine band of the tree line, fade through it and stop above it.
#[test]
fn trees_stop_at_the_tree_line() {
    let lines = Lines {
        tree: 1800.0,
        rock: 2400.0,
        snow: 2800.0,
        band: 150.0,
    };
    assert_eq!(below(lines, 1000.0), 1.0);
    assert!((below(lines, 1800.0) - 0.5).abs() < 1e-4);
    assert_eq!(below(lines, 2000.0), 0.0);
}
