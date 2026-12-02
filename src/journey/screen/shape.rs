//! The two shapes of the journey screen, one function each: the tile of a node and the card.
//! Whoever changes the look of the screen changes it here and nowhere else. Neither has a
//! border, an outline or a ring: a node is told from another by its size, its fill and its
//! icon, and the selected one by the fill of the button around it.

use bevy::prelude::*;

use super::layout::TILE;
use crate::journey::node::Standing;
use crate::ui::theme;

/// Returns the fill of the tile of a node that stands `standing`, and the colour of its icon:
/// a done node is a full white tile with a dark icon, an open one a light tile, a locked one a
/// faint tile with a dim icon.
pub fn tones(standing: Standing) -> (Color, Color) {
    match standing {
        Standing::Done => (theme::TEXT, theme::INK),
        Standing::Open => (theme::HAIRLINE, theme::TEXT),
        Standing::Locked => (theme::HOVER, theme::TEXT_OFF),
    }
}

/// Returns the side in pixels of the tile of a node that stands `standing`, at `zoom`: a
/// locked node is a smaller tile.
pub fn side(standing: Standing, zoom: f32) -> f32 {
    let full = match standing {
        Standing::Locked => theme::S5,
        _ => TILE,
    };
    full * zoom
}

/// The tile of a node that stands `standing`, at `zoom`: a square that holds its icon.
pub fn node_shape(standing: Standing, zoom: f32) -> impl Bundle {
    let side = side(standing, zoom);
    let node = Node {
        width: px(side),
        height: px(side),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(theme::RADIUS_S)),
        ..default()
    };
    (node, BackgroundColor(tones(standing).0))
}

/// The card beside the picture: a column on the panel fill of a blurred screen.
pub fn card_shape() -> impl Bundle {
    let node = Node {
        width: px(theme::span(5)),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S2),
        padding: UiRect::all(px(theme::S4)),
        overflow: Overflow::clip(),
        border_radius: BorderRadius::all(px(theme::RADIUS_M)),
        ..default()
    };
    (node, BackgroundColor(theme::GLASS))
}
