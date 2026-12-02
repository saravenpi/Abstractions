//! The Pack tab of the screen, empty: three blocks side by side in a scroll area, and the actions
//! of the pack under them. `paint` fills the holders.
//!
//! ```text
//! figure of the robot   S6   load bar and grid of the pack   S6   details of the chosen slot
//! span(4)                    span(6)                              span(5)
//! ```
//!
//! The three fit side by side from 1280 logical pixels across. On a narrower window the details
//! wrap under the two others, and the area scrolls: nothing is cut.

use bevy::prelude::*;

use super::bench::Pane;
use super::figure::figure;
use super::view::{Holder, Tabbed};
use crate::ui::{scroll_area, strip, theme};

/// Width of the block of the pack grid, in pixels: six columns of the alignment grid, which hold
/// the six cells of a row and the load bar over them.
pub const PACK: f32 = theme::span(6);

/// Pixels between the figure of the robot, the grid of the pack and the details: the widest step
/// of the spacing scale, so the armor slots and the grid never read as one block.
pub const APART: f32 = theme::S6;

/// Width of the pack detail inspector beside the list, in pixels: five columns of the grid.
pub const DETAIL: f32 = theme::span(5);

/// Returns the middle block of the pack pane: the carry-load bar over the grid of the pack.
fn pack_list() -> impl Bundle {
    let node = Node {
        width: px(PACK),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let load = Node {
        width: percent(100),
        height: px(theme::LINE_SMALL),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        column_gap: px(theme::S2),
        padding: UiRect::horizontal(px(theme::INSET)),
        margin: UiRect::bottom(px(theme::S2)),
        ..default()
    };
    let list = Node {
        flex_direction: FlexDirection::Column,
        ..default()
    };
    (node, children![(Holder::Load, load), (Holder::List, list)])
}

/// Returns the three blocks of the pack pane side by side: the figure of the robot, then the
/// grid of the pack a clear gap away, then the details of the chosen slot. On a narrow window
/// the last block wraps under the others.
fn pack_blocks() -> impl Bundle {
    let node = Node {
        width: percent(100),
        flex_shrink: 0.0,
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::FlexStart,
        column_gap: px(APART),
        row_gap: px(theme::S4),
        ..default()
    };
    let detail = Node {
        width: px(DETAIL),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        ..default()
    };
    (
        node,
        children![figure(), pack_list(), (Holder::Detail, detail)],
    )
}

/// Returns the pack pane, the Pack tab: its three blocks in a scroll area, so every one of them
/// can be reached on a small window and in a pack with many rows, and the actions under them.
pub fn pack_pane() -> impl Bundle {
    let node = Node {
        width: percent(100),
        flex_direction: FlexDirection::Column,
        min_height: px(0),
        ..default()
    };
    (
        Tabbed(Pane::Pack),
        node,
        children![
            scroll_area(children![pack_blocks()]),
            (Holder::PackDeeds, strip())
        ],
    )
}
