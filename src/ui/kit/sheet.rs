//! The detail panel of a screen that has one thing selected, as the right side of the map: a
//! frosted column with the name of the thing as its title and one line under it. The buttons are
//! in `offer`.

use bevy::prelude::*;

use crate::ui::role::Role;
use crate::ui::text::text;
use crate::ui::theme;

/// The title of a detail panel and the line under it: the name of the thing selected in heading
/// text, and what it is in small text.
pub fn sheet_title(title: &str, under: &str) -> impl Bundle {
    let node = Node {
        width: percent(100),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let name = text(title, Role::Heading, theme::TEXT);
    let line = text(under, Role::Small, theme::TEXT_2);
    (node, children![name, line])
}

/// Returns the node of a frosted column of a screen like the map: `width` pixels wide, or the
/// room left when `width` is nothing, as tall as its row, padded and rounded as a panel.
pub fn panel_node(width: Option<f32>) -> Node {
    Node {
        width: width.map_or(auto(), px),
        flex_grow: f32::from(u8::from(width.is_none())),
        flex_basis: [auto(), px(0)][usize::from(width.is_none())],
        min_width: px(0),
        height: percent(100),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S3),
        padding: UiRect::all(px(theme::S4)),
        overflow: Overflow::clip(),
        border_radius: BorderRadius::all(px(theme::RADIUS_L)),
        ..default()
    }
}
