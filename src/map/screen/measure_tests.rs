//! Tests of the measures of the map screen at the two reference windows.

use bevy::prelude::*;

use super::{DETAIL, GAP, LIST, clipped, measure, name_room};
use crate::ui::theme;

/// At 1280 by 720 the columns are 548 high, the map panel 464 wide and the map 416 square,
/// and the three columns with their gaps fill the width between the edges.
#[test]
fn the_reference_window_fits() {
    let found = measure(Vec2::new(1280.0, 720.0));
    assert_eq!(found.height, 548.0);
    assert_eq!(found.area, 464.0);
    assert_eq!(found.map, 416.0);
    let across = LIST + found.area + DETAIL + 2.0 * GAP + 2.0 * theme::EDGE;
    assert_eq!(across, 1280.0);
}

/// A window of 1920 by 1080 is the reference scaled by 1.5, so it lays out as 1280 by 720.
/// A wider window gives the room to the map, and a narrow one never takes it under its least.
#[test]
fn other_windows_keep_the_panels() {
    let wide = measure(Vec2::new(1720.0, 720.0));
    assert_eq!(wide.area, 904.0);
    assert_eq!(wide.map, 460.0);
    let narrow = measure(Vec2::new(900.0, 720.0));
    assert_eq!(narrow.map, 240.0);
}

/// Beside a distance in light-years written short, a row of the list has room for a name of
/// 13 characters, and a moon, set in, for less. A longer name ends in an ellipsis and a
/// shorter one is kept whole.
#[test]
fn a_long_name_ends_in_an_ellipsis() {
    assert_eq!(name_room("9.72 ly".len(), 0.0), 13);
    assert!(name_room("barren".len(), theme::S3) < name_room("barren".len(), 0.0));
    assert_eq!(name_room(40, 0.0), 0);
    assert_eq!(clipped("Theta Braedrieis", 13), "Theta Braedr\u{2026}");
    assert_eq!(clipped("Eta Likratu", 13), "Eta Likratu");
    assert_eq!(clipped("Eta Likratu", 5), "Eta\u{2026}");
    assert_eq!(clipped("Theta Braedrieis", 13).chars().count(), 13);
}
