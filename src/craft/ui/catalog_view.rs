//! The recipe catalog of the Workshop tab, empty: two glass columns that fill the pane and never
//! scroll as a whole. `paint` fills the holders.
//!
//! ```text
//! +- shelf, span(5) ---------+   +- recipe panel, the rest up to span(9) -------------+
//! | [All] [Craftable] [Basics]|   | [#] Mineral Rifle                       (fixed)    |
//! | [Weapons] [Armour] [Base] |   | +- scrolls --------------------------------------+ |
//! | +- scrolls ------------+  |   | | Description, wrapped                           | |
//! | | [#] Wood Planks      |  |   | | [#] Ore: flint  O                              | |
//! | |     Can make 6       |  |   | | Requirements                                   | |
//! | | [#] Torch ...        |  |   | | [#] stick                               1 / 2  | |
//! | +----------------------+  |   | +------------------------------------------------+ |
//! |                           |   | Made 4 wood planks                      (fixed)    |
//! |                           |   | [Make Enter] [Make 5 C] [Make all (6) M]           |
//! +---------------------------+   +----------------------------------------------------+
//! ```
//!
//! Only the list of the shelf and the middle of the panel scroll, each under the pointer only.
//! The name of the recipe and its actions stay in view whatever the list or the panel shows.

use bevy::prelude::*;

use super::view::Holder;
use crate::ui::{scroll_area, theme};

/// Width of the shelf of recipes, in pixels: five columns of the alignment grid.
pub const SHELF: f32 = theme::span(5);

/// Widest the recipe panel grows, in pixels: nine columns of the alignment grid, so its rows
/// never stretch across a wide window.
pub const PANEL: f32 = theme::span(9);

/// Marks the recipe catalog: it shows under every category but Tools.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecipesOnly;

/// Returns a glass column of the catalog over the blurred game, laid out by `node`: the
/// [`theme::GLASS`] fill, padded [`theme::S4`] and rounded as a panel, clipped to itself.
fn glass_column(node: Node) -> impl Bundle {
    let node = Node {
        flex_direction: FlexDirection::Column,
        min_height: px(0),
        padding: UiRect::all(px(theme::S4)),
        overflow: Overflow::clip(),
        border_radius: BorderRadius::all(px(theme::RADIUS_L)),
        ..node
    };
    (node, BackgroundColor(theme::GLASS))
}

/// Returns the shelf: the category pills over the list of recipes, which alone scrolls.
fn shelf() -> impl Bundle {
    let node = Node {
        width: px(SHELF),
        flex_shrink: 0.0,
        ..default()
    };
    let pills = Node {
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.0,
        ..default()
    };
    (
        glass_column(node),
        children![(Holder::Categories, pills), scroll_area(Holder::Recipes)],
    )
}

/// Returns the recipe panel: the name of the recipe at the top, what it needs in the middle,
/// which scrolls when it is long, and its actions pinned at the bottom.
fn panel() -> impl Bundle {
    let node = Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_width: px(0),
        max_width: px(PANEL),
        row_gap: px(theme::S2),
        ..default()
    };
    let head = Node {
        width: percent(100),
        flex_shrink: 0.0,
        ..default()
    };
    let foot = Node {
        width: percent(100),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S2),
        ..default()
    };
    (
        glass_column(node),
        children![
            (Holder::Recipe, head),
            scroll_area(Holder::Needs),
            (Holder::Craft, foot)
        ],
    )
}

/// Returns the recipe catalog: the shelf and the panel side by side, as tall as the pane.
pub fn catalog_view() -> impl Bundle {
    let node = Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(0),
        column_gap: px(theme::GUTTER),
        ..default()
    };
    (RecipesOnly, node, children![shelf(), panel()])
}
