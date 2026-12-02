//! Tests of the rules of the screen that need no drawing: when it opens and closes, how a
//! locked, an open and a done node are told apart, the zoom, and where a click or a key puts
//! the picture.

use bevy::prelude::*;

use super::hands::centre;
use super::layout::{GAP, NAME, TILE, USUAL, ZOOMS, spots};
use super::open::next_state;
use super::paint::offset;
use super::shape::{side, tones};
use super::{Journey, View};
use crate::journey::node::Standing;
use crate::ui::theme;

/// The screen opens on its key where it can, and closes on its key, on Escape, or as soon as
/// it cannot be open.
#[test]
fn the_key_opens_and_the_key_or_escape_closes() {
    assert_eq!(next_state(false, true, (true, false)), Some(Journey::Open));
    assert_eq!(next_state(false, false, (true, false)), None);
    assert_eq!(next_state(false, true, (false, true)), None);
    assert_eq!(next_state(true, true, (true, false)), Some(Journey::Closed));
    assert_eq!(next_state(true, true, (false, true)), Some(Journey::Closed));
    assert_eq!(
        next_state(true, false, (false, false)),
        Some(Journey::Closed)
    );
    assert_eq!(next_state(true, true, (false, false)), None);
}

/// The three standings differ by fill, by the colour of the icon and, for a locked node, by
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
    assert!(side(Standing::Locked, 1.0) < side(Standing::Open, 1.0));
    assert_eq!(side(Standing::Open, 1.0), side(Standing::Done, 1.0));
    assert_eq!(side(Standing::Locked, 1.0) % 4.0, 0.0);
    assert_eq!(tones(Standing::Done), (theme::TEXT, theme::INK));
    assert_ne!(
        tones(Standing::Open).0.alpha(),
        tones(Standing::Locked).0.alpha()
    );
}

/// A tile scales with the zoom and always fits the room of a tile.
#[test]
fn a_tile_scales_with_the_zoom() {
    for zoom in ZOOMS {
        assert_eq!(side(Standing::Done, zoom), TILE * zoom);
        assert!(side(Standing::Locked, zoom) <= TILE * zoom);
    }
}

/// The view opens at the usual zoom, which is the scale the layout is measured at, and a zoom
/// out of range is held to the last one.
#[test]
fn the_view_opens_at_the_usual_zoom() {
    assert_eq!(View::default().factor(), 1.0);
    assert_eq!(ZOOMS[USUAL], 1.0);
    assert!(ZOOMS.windows(2).all(|pair| pair[0] < pair[1]));
    let far = View {
        selected: 0,
        zoom: 99,
    };
    assert_eq!(far.factor(), ZOOMS[ZOOMS.len() - 1]);
}

/// The picture hangs so that the point panned to stands in the middle of its frame, on whole
/// pixels, and the middle of a cell is the middle of its tile and its name.
#[test]
fn the_pan_puts_a_point_in_the_middle() {
    assert_eq!(offset(Vec2::ZERO, 1.0), Vec2::ZERO);
    assert_eq!(
        offset(Vec2::new(100.0, 40.0), 1.5),
        Vec2::new(-150.0, -60.0)
    );
    assert_eq!(offset(Vec2::new(33.0, 7.0), 0.5), Vec2::new(-17.0, -4.0));
    let spot = spots()[0];
    let wide = TILE + GAP + NAME;
    assert_eq!(centre(spot), spot + Vec2::new(wide / 2.0, TILE / 2.0));
}
