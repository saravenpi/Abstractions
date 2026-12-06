//! Tests that the chest screen fits every window from 960 by 540 to 2560 by 1440 at every
//! interface size: its two grids side by side, the chest with a row of cells and its buttons, the
//! pack with a row of cells and its hotbar, and the details only where they have room.

use super::chest_page::{ROOM, SIDE, roomy, stored_words};
use super::grid::CELL;
use super::tests_fit::{layouts, panes};
use super::view::APART;
use crate::ui::theme;

/// The chest and the pack stand side by side in every window, and the details show at 1280 by
/// 720 at the normal size, not on the narrowest window.
#[test]
fn the_two_grids_fit_side_by_side() {
    for window in layouts() {
        let both = 2.0 * theme::EDGE + 2.0 * SIDE + APART;
        assert!(both <= window.x, "{window}: {both}");
    }
    assert!(roomy(1280.0) && !roomy(960.0) && ROOM <= 1280.0);
}

/// The chest keeps its heading with Sort, a row of its cells and Quick stack under the margin of
/// its row in view, and the pack its
/// heading, a row of its cells, the heading of the hotbar and the hotbar, in every window.
#[test]
fn each_column_keeps_a_row_of_cells_in_view() {
    let chest = theme::ROW_HEIGHT + CELL + theme::S4 + theme::ROW_HEIGHT + 2.0 * theme::S3;
    let pack = 2.0 * theme::LINE_SMALL + 2.0 * CELL + 3.0 * theme::S3;
    for window in layouts() {
        let room = panes(window);
        assert!(
            chest <= room && pack <= room,
            "{window}: {chest}, {pack} in {room}"
        );
    }
}

/// The heading of a chest says it is empty, how many of its slots it uses, or that it is full.
#[test]
fn a_chest_says_how_full_it_is() {
    assert_eq!(stored_words(0, 24), "Empty");
    assert_eq!(stored_words(12, 24), "12 / 24");
    assert_eq!(stored_words(24, 24), "Full");
}
