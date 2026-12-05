//! Tests of the measures of the map screen at the two reference windows.

use bevy::prelude::*;

use super::{DETAIL, GAP, LIST, measure};
use crate::ui::theme;

/// At 1280 by 720 the columns are 524 high, the map panel 480 wide and the map 432 square,
/// and the three columns with their gaps fill the width between the edges.
#[test]
fn the_reference_window_fits() {
    let found = measure(Vec2::new(1280.0, 720.0));
    assert_eq!(found.height, 524.0);
    assert_eq!(found.area, 480.0);
    assert_eq!(found.map, 432.0);
    let across = LIST + found.area + DETAIL + 2.0 * GAP + 2.0 * theme::EDGE;
    assert_eq!(across, 1280.0);
}

/// A window of 1920 by 1080 is the reference scaled by 1.5, so it lays out as 1280 by 720.
/// A wider window gives the room to the map, and a narrow one never takes it under its least.
#[test]
fn other_windows_keep_the_panels() {
    let wide = measure(Vec2::new(1720.0, 720.0));
    assert_eq!(wide.area, 920.0);
    assert_eq!(wide.map, 444.0);
    let narrow = measure(Vec2::new(900.0, 720.0));
    assert_eq!(narrow.map, 240.0);
}
