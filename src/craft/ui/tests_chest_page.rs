//! Tests that the chest screen fits every window from 960 by 540 to 2560 by 1440 at every
//! interface size: its two grids side by side, the chest with a row of cells and its buttons, the
//! pack with a row of cells and its hotbar, and the details only where they have room.

use super::chest_page::{ROOM, SIDE, roomy};
use super::grid::CELL;
use super::tests_fit::{layouts, panes};
use super::view::APART;
use crate::ui::theme;

/// The chest and the pack stand side by side in every window, and the details show only in a
/// window that has room for them beside the two.
#[test]
fn the_two_grids_fit_side_by_side() {
    for window in layouts() {
        let both = 2.0 * theme::EDGE + 2.0 * SIDE + APART;
        assert!(both <= window.x, "{window}: {both}");
        assert_eq!(roomy(window.x), window.x >= ROOM, "{window}");
    }
}

/// The chest keeps its heading, a row of its cells and its buttons in view, and the pack its
/// heading, a row of its cells, the heading of the hotbar and the hotbar, in every window.
#[test]
fn each_column_keeps_a_row_of_cells_in_view() {
    let chest = theme::LINE_SMALL + CELL + theme::ROW_HEIGHT + 2.0 * theme::S3;
    let pack = 2.0 * theme::LINE_SMALL + 2.0 * CELL + 3.0 * theme::S3;
    for window in layouts() {
        let room = panes(window);
        assert!(
            chest <= room && pack <= room,
            "{window}: {chest}, {pack} in {room}"
        );
    }
}
