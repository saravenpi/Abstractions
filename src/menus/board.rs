//! The panels of the main menu. It has no veil, so the title picture shows at full light, and
//! each of its three zones sits on its own panel instead: the name of the game, the entries and
//! the key legend.

use bevy::prelude::*;

use crate::ui::theme;

/// Grid columns of the entries: room for the longest, "Check for updates", with its icon and
/// its chevron.
const COLUMNS: u32 = 5;

/// Marks a panel of the main menu: the title, the entries and the key legend each sit on one,
/// filled with `PANEL`, so they read over any picture of the title screen.
#[derive(Component)]
pub struct Board;

/// A panel of the main menu laid out by `node`, rounded by `border_radius`.
fn board(node: Node, border_radius: BorderRadius) -> impl Bundle {
    let node = Node {
        margin: UiRect::left(px(theme::INSET)),
        border_radius,
        ..node
    };
    (Board, node, BackgroundColor(theme::PANEL))
}

/// A panel one line high that hugs what it holds: the name of the game, and the key legend.
pub(super) fn plate(height: f32) -> impl Bundle {
    let node = Node {
        min_height: px(height),
        align_items: AlignItems::Center,
        padding: UiRect::horizontal(px(theme::S3)),
        ..default()
    };
    board(node, BorderRadius::all(px(theme::RADIUS_M)))
}

/// The panel of the entries: a column [`COLUMNS`] wide inside its padding.
pub(super) fn entries_board() -> impl Bundle {
    let node = Node {
        width: px(theme::span(COLUMNS) + 2.0 * theme::S3),
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.0,
        align_self: AlignSelf::FlexStart,
        padding: UiRect::all(px(theme::S3)),
        ..default()
    };
    board(node, BorderRadius::all(px(theme::RADIUS_L)))
}
