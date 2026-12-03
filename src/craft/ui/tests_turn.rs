//! Tests of the turn after a first craft: it walks every step once in order and then rests, and
//! a turned picture is drawn and kept apart from the picture at rest.

use super::models::ItemPreview;
use super::render3d::{handle_3d, render_preview};
use super::tune::{FIRST_TURN, TURNS};
use super::turn::step_at;
use crate::craft::gun::KINDS;
use crate::craft::matter::Mineral;

/// The turn starts at rest, takes every step once and in order, and is over after
/// [`FIRST_TURN`] seconds.
#[test]
fn the_turn_walks_every_step_once() {
    assert_eq!(step_at(0.0), Some(0));
    let ticks = 10 * u32::from(TURNS);
    let mut seen: Vec<u8> = (0..ticks)
        .filter_map(|tick| step_at(FIRST_TURN * tick as f32 / ticks as f32))
        .collect();
    seen.dedup();
    assert_eq!(seen, (0..TURNS).collect::<Vec<_>>());
    assert_eq!(step_at(FIRST_TURN), None);
    assert_eq!(step_at(FIRST_TURN * 2.0), None);
}

/// A quarter turn of a gun, which no quarter turn maps onto itself, draws another picture, under
/// another handle, than the picture at rest.
#[test]
fn a_turned_picture_is_its_own() {
    let item = ItemPreview::Gun(KINDS[0], Mineral::Copper);
    let quarter = TURNS / 4;
    assert_ne!(
        render_preview(&item, 32, 0, 0),
        render_preview(&item, 32, 0, quarter)
    );
    assert_ne!(handle_3d(&item, 32, 0, 0), handle_3d(&item, 32, 0, quarter));
}
