//! The pointer tile: a card that can be chosen. It is a button with no keyboard focus: the
//! screen that holds it moves its own cursor and marks the chosen one with [`Selected`], which
//! tints it with `SELECT`. The pointer tints the one under it with `HOVER`.
//!
//! ```text
//! card      [ picture | words ............ | numbers ]   padding S3, blocks S3 apart
//! ```

use bevy::prelude::*;

use super::item::frame;
use super::style::Selected;
use super::theme;

/// Marks a card.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Tile;

/// A card the pointer can choose: blocks side by side, [`theme::S3`] apart and from its edge,
/// tinted while `chosen`. Its children are its blocks; on a narrow card the last ones wrap to a
/// line of their own, [`theme::S3`] under the others.
pub fn card(chosen: bool) -> impl Bundle {
    let node = Node {
        width: percent(100),
        flex_shrink: 0.0,
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::FlexStart,
        column_gap: px(theme::S3),
        row_gap: px(theme::S3),
        padding: UiRect::all(px(theme::S3)),
        border_radius: BorderRadius::all(px(theme::RADIUS_M)),
        ..default()
    };
    (Tile, frame(), Selected(chosen), node)
}
