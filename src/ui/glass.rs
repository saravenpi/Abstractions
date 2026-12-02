//! The glass surfaces: a panel over the blurred backdrop of a screen, and a card on a panel.
//!
//! Glass has no border and no edge line. Its depth comes from the blur behind it, its light
//! tint and the tone step between a panel and a card. Corners come from the radius tokens.

use bevy::prelude::*;

use super::theme;

/// A glass panel over the blurred backdrop of a screen: a column on the [`theme::GLASS`] fill,
/// rounded by [`theme::RADIUS_L`] and padded [`theme::S4`], with no border. Use it for a panel
/// or a dialog on a [`super::root`]. A card inside it takes [`glass_card`].
pub fn glass() -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(theme::S4)),
            border_radius: BorderRadius::all(px(theme::RADIUS_L)),
            ..default()
        },
        BackgroundColor(theme::GLASS),
    )
}

/// A card on a [`glass`] panel: a column one step lighter, on the [`theme::GLASS_RAISED`] fill,
/// rounded by [`theme::RADIUS_M`] and padded [`theme::S3`]. Use it to set a group of a panel
/// apart, where space alone does not.
pub fn glass_card() -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(theme::S3)),
            border_radius: BorderRadius::all(px(theme::RADIUS_M)),
            ..default()
        },
        BackgroundColor(theme::GLASS_RAISED),
    )
}
