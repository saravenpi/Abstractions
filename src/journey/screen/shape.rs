//! The shapes of the journey screen, one function each: the tile of an entry, a row of the
//! list, the glass columns and the pill of an action. Whoever changes the look of the screen changes it here and
//! nowhere else. None has a border, an outline or a ring: an entry is told from another by the
//! size and the fill of its tile, and the chosen one by the fill of its row.

use bevy::prelude::*;

use crate::journey::node::Standing;
use crate::ui::{Icon, Primary, Role, Tone, entry, frame, picture, theme};

/// Side in pixels of the room of a tile: every tile takes the same room, so the names line up.
pub const TILE: f32 = theme::S5;

/// Width in pixels a name of an achievement is held to, so it reads at a glance in a row, in
/// the panel and on the HUD.
pub const NAME: f32 = 128.0;

/// Letters of small text that fit in [`NAME`].
pub const NAME_CHARS: usize = (NAME / Role::Small.glyph()) as usize;

/// Width of the shelf, in pixels: five columns of the alignment grid.
pub const SHELF: f32 = theme::span(5);

/// Widest the panel grows, in pixels: nine columns of the alignment grid.
pub const PANEL: f32 = theme::span(9);

/// Returns the fill of the tile of an entry that stands `standing`, and the colour of its icon:
/// a done one is a full white tile with a dark icon, an open one a light tile, a locked one a
/// faint tile with a dim icon.
pub fn tones(standing: Standing) -> (Color, Color) {
    match standing {
        Standing::Done => (theme::TEXT, theme::INK),
        Standing::Open => (theme::HAIRLINE, theme::TEXT),
        Standing::Locked => (theme::HOVER, theme::TEXT_OFF),
    }
}

/// Returns the side in pixels of the tile of an entry that stands `standing`: a locked one is a
/// smaller tile.
pub fn side(standing: Standing) -> f32 {
    match standing {
        Standing::Locked => theme::S4,
        _ => TILE,
    }
}

/// The tile of an entry that stands `standing` with its `icon`, in the middle of its room.
pub fn tile(icon: Icon, standing: Standing) -> impl Bundle {
    let room = Node {
        width: px(TILE),
        height: px(TILE),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let (fill, paint) = tones(standing);
    let square = Node {
        width: px(side(standing)),
        height: px(side(standing)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(theme::RADIUS_S)),
        ..default()
    };
    let glyph = picture(icon, paint, side(standing) / 2.0);
    (
        room,
        children![(square, BackgroundColor(fill), children![glyph])],
    )
}

/// A row of the list: its tile beside its words, the full width of the shelf.
pub fn row() -> Node {
    Node {
        width: percent(100),
        flex_shrink: 0.0,
        padding: UiRect::all(px(theme::S2)),
        column_gap: px(theme::S2),
        align_items: AlignItems::Center,
        border_radius: BorderRadius::all(px(theme::RADIUS_S)),
        ..default()
    }
}

/// A glass block over the blurred game, laid out by `node`: the [`theme::GLASS`] fill, padded
/// [`theme::S4`] and rounded as a panel, clipped to itself so nothing it holds spills out.
pub fn glass_column(node: Node) -> impl Bundle {
    let node = Node {
        min_height: px(0),
        padding: UiRect::all(px(theme::S4)),
        overflow: Overflow::clip(),
        border_radius: BorderRadius::all(px(theme::RADIUS_L)),
        ..node
    };
    (node, BackgroundColor(theme::GLASS))
}

/// A pointer button with an icon and a label and no key: `ui::action` without its keycap. A label
/// of [`Tone::Accent`] makes it the primary action, filled white. Its key, when it has one, still
/// works and is listed in Options, Controls.
pub fn pill(symbol: Icon, words: &str, tone: Tone) -> impl Bundle + use<> {
    let node = Node {
        align_items: AlignItems::Center,
        height: px(theme::ROW_HEIGHT),
        flex_shrink: 0.0,
        padding: UiRect::horizontal(px(theme::INSET)),
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..default()
    };
    let face = entry(symbol, words, Role::Small, tone);
    (
        frame(),
        Primary(tone == Tone::Accent),
        node,
        children![face],
    )
}
