//! The sizes and the wear bar shared by the pictures of tools: the size of a tool on the hotbar of
//! the game, the snap of a picture to whole physical pixels, and the bar of what is left of an
//! edge.

use bevy::prelude::*;

use crate::ui::meter;

/// Logical size of the icon of a tool in a slot of the hotbar of the game, the icon slot size.
pub const HUD: f32 = 24.0;

/// Returns the pixels a picture `size` logical pixels wide takes at `scale` physical pixels per
/// logical one, whole and at least one, and the logical size that covers exactly that many.
pub fn snap(size: f32, scale: f32) -> (u32, f32) {
    let pixels = (size * scale).round().max(1.0);
    (pixels as u32, pixels / scale.max(f32::EPSILON))
}

/// Returns a wear bar `width` pixels wide, filled with what is left of the edge of a tool `worn` 0
/// to 1: empty once the edge is dull. The bar of an unworn tool keeps its room but is hidden, so it
/// is never taken for the accent bar of the held slot. It takes no room and draws nothing while wear
/// does nothing, see [`super::worn`].
pub fn wear_bar(width: f32, worn: f32) -> impl Bundle {
    let node = Node {
        display: super::worn::display(),
        ..default()
    };
    let shown = if worn <= 0.0 {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    (node, shown, children![meter(width, 1.0 - worn)])
}
