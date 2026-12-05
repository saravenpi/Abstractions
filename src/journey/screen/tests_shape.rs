//! Tests of the shapes of the screen: a locked, an open and a done entry are told apart by the
//! fill and the size of their tile, never by an outline, and every tile fits its room on the
//! grid.

use super::shape::{PANEL, SHELF, TILE, side, tones};
use crate::journey::node::Standing;
use crate::ui::theme;

/// The three standings differ by fill, by the colour of the icon and, for a locked entry, by
/// the size of the tile: never by colour alone, and never by an outline.
#[test]
fn the_standings_are_told_apart_by_fill_and_shape() {
    let all = [Standing::Locked, Standing::Open, Standing::Done];
    for (at, a) in all.iter().enumerate() {
        for b in &all[at + 1..] {
            assert_ne!(tones(*a).0, tones(*b).0, "{a:?} and {b:?} share a fill");
            assert_ne!(
                tones(*a).1,
                tones(*b).1,
                "{a:?} and {b:?} share an icon tone"
            );
        }
    }
    assert!(side(Standing::Locked) < side(Standing::Open));
    assert_eq!(side(Standing::Open), side(Standing::Done));
    assert_eq!(tones(Standing::Done), (theme::TEXT, theme::INK));
}

/// Every tile fits the room of a tile, and every size is a multiple of four.
#[test]
fn every_tile_fits_its_room_on_the_grid() {
    for standing in [Standing::Locked, Standing::Open, Standing::Done] {
        assert!(side(standing) <= TILE);
        assert_eq!(side(standing) % 4.0, 0.0);
    }
    for size in [TILE, SHELF, PANEL] {
        assert_eq!(size % 4.0, 0.0, "{size}");
    }
    const { assert!(SHELF < PANEL) };
}
