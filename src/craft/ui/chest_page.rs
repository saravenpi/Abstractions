//! The pieces of the pack screen that the chest screen is built from, so the two look alike: the
//! frame with its bar on top and its line of keys at the bottom, the frosted columns, the headings,
//! and the details of an item.

use bevy::prelude::*;

use super::grid::GRID;
use super::view::{APART, DETAIL_LEAST, band, panel};
use crate::ui::{Blurred, page_frame, spacer, tab_pill, theme};

pub use super::grid_detail::{chosen, inspect_entry, whereabouts};
pub use super::view_tabs::heading;

/// Width in pixels of a column that holds a grid: the grid and the padding of its panel.
pub const SIDE: f32 = GRID + 2.0 * theme::S4;

/// Narrowest window in logical pixels that holds the two grids and the details beside them.
pub const ROOM: f32 = 2.0 * (theme::EDGE + APART + SIDE) + DETAIL_LEAST;

/// Returns the screen on the blurred game: the bar on top with the tab named `title` and `close`
/// at its right end, the `columns` in the middle, and the line of `keys` at the bottom.
pub fn page(
    title: &str,
    close: impl Bundle,
    columns: impl Bundle,
    keys: impl Bundle,
) -> impl Bundle {
    let bar = (
        band(Some(theme::ROW_HEIGHT)),
        children![tab_pill(title, true), spacer(), close],
    );
    let middle = Node {
        margin: UiRect::vertical(px(APART)),
        align_items: AlignItems::Stretch,
        column_gap: px(APART),
        ..band(None)
    };
    let foot = (band(Some(theme::LINE_SMALL)), children![keys]);
    (
        page_frame(theme::SCRIM),
        Blurred,
        children![bar, (middle, columns), foot],
    )
}

/// Returns a frosted column as wide as a grid, holding `parts`.
pub fn side(parts: impl Bundle) -> impl Bundle {
    panel(Some(SIDE), SIDE, parts)
}

/// Returns the frosted column of the details, as wide as the room the grids leave, holding
/// `parts`.
pub fn detail_side(parts: impl Bundle) -> impl Bundle {
    panel(None, 0.0, parts)
}

/// Returns whether a window `wide` logical pixels across has room for the details beside the
/// two grids.
pub fn roomy(wide: f32) -> bool {
    wide >= ROOM
}
