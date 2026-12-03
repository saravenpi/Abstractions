//! Tests that the three blocks of the Pack tab fit: the figure of the robot holds its slots, its
//! picture and its numbers, the grid fits its block, and the three stand side by side from 1280
//! pixels across. Under that the details wrap below the two others and the pane scrolls. The grid
//! has as many slots as the pack says.

use super::blocks::{APART, DETAIL, PACK};
use super::figure::{DOLL, FIGURE};
use super::grid::{CELL, COLS, GRID, stepped};
use super::tests_fit::{layouts, wide};
use crate::craft::pack::{BAR_SLOTS, Pack};
use crate::ui::{Role, STAT_LABEL, STAT_METER, theme};

/// The grid of the pack fits its block.
const _: () = assert!(GRID <= PACK);

/// The armor slots, the picture and the backpack slot fit across the figure, and so does its
/// longest number row. The four armor slots fit the height of the picture, and the grid fits its
/// block.
#[test]
fn the_figure_and_the_grid_fit_their_blocks() {
    let around = 2.0 * (CELL + theme::S3) + DOLL.0;
    let stat = STAT_LABEL + STAT_METER + 2.0 * theme::S2 + wide(13, Role::Small.size());
    assert!(around <= FIGURE && stat <= FIGURE);
    assert!(4.0 * CELL + 3.0 * theme::S2 <= DOLL.1);
}

/// The figure and the grid always stand side by side with the widest gap of the scale between
/// them, and the details stand beside them on a window 1280 logical pixels across or more.
#[test]
fn the_blocks_stand_apart_on_every_window() {
    assert_eq!(APART, theme::S6);
    for window in layouts() {
        let inner = window.x - 2.0 * theme::EDGE;
        assert!(FIGURE + APART + PACK <= inner, "{window}: pack");
        if window.x >= 1280.0 {
            let blocks = FIGURE + APART + PACK + APART + DETAIL;
            assert!(blocks <= inner, "{window}: blocks");
        }
    }
}

/// The capacity of the pack counts every slot of its grid, hotbar included, and the arrow keys
/// wrap inside the slots behind the hotbar, whatever the count.
#[test]
fn the_grid_follows_the_capacity_of_the_pack() {
    let pack = Pack::default();
    assert_eq!(pack.capacity(), pack.grid.len());
    for capacity in [pack.capacity(), 36, 40] {
        let last = capacity - 1;
        for at in BAR_SLOTS..=last {
            for step in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = stepped(at, step, capacity);
                assert!((BAR_SLOTS..=last).contains(&next), "{capacity}: {at}");
            }
        }
        assert_eq!(stepped(BAR_SLOTS, (0, 1), capacity), BAR_SLOTS + 1);
        assert_eq!(stepped(BAR_SLOTS, (1, 0), capacity), BAR_SLOTS + COLS);
        assert_eq!(stepped(BAR_SLOTS + COLS, (-1, 0), capacity), BAR_SLOTS);
    }
}
