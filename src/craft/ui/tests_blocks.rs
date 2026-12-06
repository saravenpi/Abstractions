//! Tests that the columns of the Pack tab fit every window: on the reference window the list and
//! the detail panel keep the widths of the map and the centre holds the grid; on a narrower one
//! the side columns give way, and under `LIST_ROOM` the list hides before the grid is cut. The
//! whole screen spawns, and the heading over the grid fits it.

use bevy::ecs::world::CommandQueue;
use bevy::prelude::{Commands, World};

use super::grid::{CELL, COLS, GAP, GRID};
use super::tests_fit::{layouts, wide};
use super::view::{
    APART, CENTRE_LEAST, DETAIL, DETAIL_LEAST, Holder, LIST, LIST_LEAST, LIST_ROOM, RECIPE_LEAST,
    spawn,
};
use crate::craft::pack::{BAR_SLOTS, Pack};
use crate::ui::{KEY_GAP, Role, theme};

/// The room the three columns share on a window `width` logical pixels across.
const fn inner(width: f32) -> f32 {
    width - 2.0 * theme::EDGE - 2.0 * APART
}

/// On the reference window the side columns keep their widths, give way from them, and the
/// centre holds the grid. The reference window shows the list.
const _: () = assert!(LIST + DETAIL + CENTRE_LEAST <= inner(1280.0));
const _: () = assert!(LIST_LEAST < LIST && DETAIL_LEAST < DETAIL && LIST_ROOM <= 1280.0);

/// The grid is its six columns and the gaps between them.
#[test]
fn the_grid_is_its_cells_and_gaps() {
    assert_eq!(GRID, COLS as f32 * CELL + (COLS as f32 - 1.0) * GAP);
}

/// On every window the game supports, the columns give way enough for the grid: all three from
/// `LIST_ROOM` across, and the grid and the details without the list under it. The three columns
/// of the Craft tab fit every window.
#[test]
fn the_side_columns_give_way_on_every_window() {
    for window in layouts() {
        let three = LIST_LEAST + DETAIL_LEAST + CENTRE_LEAST;
        let two = DETAIL_LEAST + CENTRE_LEAST + APART;
        let fits = [two, three][usize::from(window.x >= LIST_ROOM)];
        assert!(fits <= inner(window.x) + APART, "{window}");
        assert!(
            LIST_LEAST + RECIPE_LEAST + DETAIL_LEAST <= inner(window.x),
            "{window}"
        );
    }
}

/// The capacity of the pack counts every slot of its grid, hotbar included, and the hotbar is a
/// row of the grid's width.
#[test]
fn the_grid_follows_the_capacity_of_the_pack() {
    let pack = Pack::default();
    assert_eq!(pack.capacity(), pack.grid.len());
    assert_eq!(BAR_SLOTS, COLS);
}

/// The whole screen spawns: no part of it brings a component twice, which panics at the spawn.
#[test]
fn the_screen_spawns_whole() {
    let mut world = World::new();
    let mut queue = CommandQueue::default();
    spawn(&mut Commands::new(&mut queue, &world));
    queue.apply(&mut world);
    let holders = world.query::<&Holder>().iter(&world).count();
    assert!(holders >= 15, "{holders} holders");
}

/// The heading over the grid holds its name, its longest words and Sort within the width of the
/// grid.
#[test]
fn the_grid_heading_fits_the_grid() {
    let small = Role::Small.size();
    let name = wide(4, small) + 4.0 * theme::CAPS_SPACING;
    let words = wide("All on the hotbar".len().max("24 / 24".len()), small);
    let sort = 2.0 * theme::S3 + theme::ICON + KEY_GAP + wide(4, small);
    assert!(name + theme::S3 + words + theme::S3 + sort <= GRID);
}
