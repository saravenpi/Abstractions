//! The pieces of the pack screen that the chest screen is built from, so the two look alike: the
//! frame with its bar on top and its line of keys at the bottom, the frosted columns, the headings,
//! and the details of an item.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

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

/// Marks the column of the details, hidden on a window too narrow for it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetailSide;

/// The window and the interface scale, which say whether the details have room, and the column
/// of the details.
type Fit<'w, 's> = (
    Option<Single<'w, 's, &'static Window, With<PrimaryWindow>>>,
    Option<Res<'w, UiScale>>,
    Query<'w, 's, &'static mut Node, With<DetailSide>>,
);

/// Shows the column of the details only on a window wide enough for it, every frame the chest
/// screen is open, so a change of the window or of the interface size shows or hides it at once.
pub fn fit((window, scale, mut sides): Fit) {
    let scale = scale.map_or(1.0, |scale| scale.0);
    let shown = window.is_none_or(|window| roomy(window.width() / scale));
    let display = [Display::None, Display::Flex][usize::from(shown)];
    for mut node in &mut sides {
        if node.display != display {
            node.display = display;
        }
    }
}

/// Returns how full a store that holds `used` of its `slots` is: "Empty", "Full", or "12 / 24".
pub fn stored_words(used: usize, slots: usize) -> String {
    match used {
        0 => "Empty".to_string(),
        full if full >= slots => "Full".to_string(),
        _ => format!("{used} / {slots}"),
    }
}
