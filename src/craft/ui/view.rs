//! The skeleton of the open screen over the blurred game, on the shared page: three tabs, Pack,
//! Craft and Recipes, and the load in the heading zone; the pane of the open tab in the content zone, the
//! hotbar under it on both tabs; Close and the key legend in the footer. `paint` fills the holders
//! and shows the pane of the open tab only, so crafting shows only when it is asked for.
//!
//! ```text
//! [ Pack ]  Craft by hand  Recipes  Tab               4.2 of 29.7 kg carried, pace 100%
//!
//! [Head ]  +-------+            Load [####----] 4.2 / 29.7 kg     [#] Flint knife
//! [Chest]  | robot | [Back]     [ ][ ][ ][ ][ ][ ]                    Pack storage
//! [Legs ]  |       |            [ ][ ][ ][ ][ ][ ]                Condition [#####-]
//! [Boots]  +-------+            [ ][ ][ ][ ][ ][ ]                Reach     [###---]
//! Health [#####] 100%          [ ][ ][ ][ ][ ][ ]
//! Hold Enter   Sort S   Drop X
//!                               [1 ][2 ][3 ][4 ][5 ][6 ]
//!                               [==]
//! Close Esc      Craft Tab   Pick Arrows   Slot 1-6   Drop half Shift X   Take Click
//!                Move Drag   Half Right drag   Split Right click   To hotbar Shift click
//! ```
//!
//! The hotbar is a row of the same cells as the grid, right under it, each with its number key,
//! the held one marked along its foot. The legend names every move of the keys and every gesture
//! of the mouse that has no button, and wraps to a second line when the window is narrow.
//!
//! The Craft tab shows, under the Tools category, the intent tiles, the line on the intent, the
//! tool cards and the actions on the focused one; under any other category it shows the recipe
//! catalog of `catalog_view` in place of the three blocks of the pack. The Recipes guide is drawn
//! on the same catalog, read only.

use bevy::prelude::*;

use super::Workshop;
use super::bench::Pane;
use super::blocks::{APART, pack_pane};
use super::catalog_view::catalog_view;
use super::click::Press;
use super::figure::FIGURE;
use super::grid::{CELL, GAP};
use super::legend;
use crate::ui::{
    Role, back, line, page, page_body, page_foot, page_head, page_status, scroll_area, strip, text,
    theme,
};

/// Marks the pane of a tab: only the pane of the open tab shows.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tabbed(pub Pane);

/// Marks the part of the Workshop shown only when the Tools category is active.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolsOnly;

/// The holders `paint` fills again when what they show changes.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holder {
    /// The two tabs in the heading zone.
    Tabs,
    /// The carry-load summary bar above the pack list.
    Load,
    /// The armor slots and the backpack slot around the picture of the robot.
    Worn,
    /// The grid of the pack, as many slots as it has.
    List,
    /// The details of the focused pack slot beside the grid.
    Detail,
    /// The actions under the pack.
    PackDeeds,
    /// The crafting category pills in the Workshop, over the tools and over the recipe list.
    Categories,
    /// The four intent tiles (Tools category).
    Intents,
    /// The tool cards (Tools category).
    Cards,
    /// The actions under the tool cards.
    Deeds,
    /// The rows of the recipe list, in the scrolling column of the shelf.
    Recipes,
    /// The picture and the name of the chosen recipe, at the top of the recipe panel.
    Recipe,
    /// What the chosen recipe is and needs, in the scrolling middle of the recipe panel.
    Needs,
    /// The note and the actions on the chosen recipe, pinned at the bottom of the recipe panel.
    Craft,
    /// The six hotbar slots.
    Slots,
    /// The key legend of the pane the keys drive.
    Legend,
}

/// The texts `paint` writes again.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Words {
    /// The load, at the right of the heading zone.
    Status,
    /// The line that explains the chosen intent.
    Explain,
}

/// Returns the row of the four intent tiles, at the top of the procedural Tools view.
fn intent_row() -> impl Bundle {
    let node = Node {
        height: px(theme::ROW_TALL),
        flex_shrink: 0.0,
        column_gap: px(theme::S2),
        ..default()
    };
    (Holder::Intents, node)
}

/// Returns the line that explains the chosen intent, on the label line of the tiles.
fn explain_line() -> impl Bundle {
    let node = Node {
        min_height: px(theme::LINE_SMALL),
        margin: UiRect::new(px(theme::INSET), px(0), px(theme::S2), px(0)),
        flex_shrink: 0.0,
        ..default()
    };
    (
        Words::Explain,
        text("", Role::Small, theme::TEXT_2),
        TextLayout::no_wrap(),
        node,
    )
}

/// Returns the room of the tool cards: it takes the height the pane has left, and scrolls.
fn cards_area() -> impl Bundle {
    let node = Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(0),
        flex_direction: FlexDirection::Column,
        margin: UiRect::top(px(theme::S3)),
        ..default()
    };
    (node, children![scroll_area(Holder::Cards)])
}

/// Returns the tools part of the workshop pane: the category pills, the intent tiles, the line
/// on the chosen intent, the tool cards in a scroll area and the actions under them.
fn tools_view() -> impl Bundle {
    let node = Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(0),
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let pills = Node {
        flex_direction: FlexDirection::Column,
        ..default()
    };
    (
        ToolsOnly,
        node,
        children![
            (Holder::Categories, pills),
            intent_row(),
            explain_line(),
            cards_area(),
            (Holder::Deeds, strip()),
        ],
    )
}

/// Returns the pane of the Craft tab: the tools part under the Tools category, the recipe catalog
/// under any other. It shows on Craft and on the Recipes guide.
fn workshop_pane() -> impl Bundle {
    let node = Node {
        display: Display::None,
        flex_grow: 1.0,
        min_width: px(0),
        min_height: px(0),
        flex_direction: FlexDirection::Column,
        ..default()
    };
    (
        Tabbed(Pane::Craft),
        node,
        children![tools_view(), catalog_view()],
    )
}

/// Returns the content zone: the pane of the open tab, the hotbar under it on both tabs.
fn body() -> impl Bundle {
    let panes = Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(0),
        ..default()
    };
    let slots = Node {
        height: px(CELL),
        flex_shrink: 0.0,
        column_gap: px(GAP),
        margin: UiRect::new(px(FIGURE + APART), px(0), px(theme::S3), px(0)),
        ..default()
    };
    (
        page_body(FlexDirection::Column),
        children![
            (panes, children![pack_pane(), workshop_pane()]),
            (Holder::Slots, slots)
        ],
    )
}

/// Spawns the empty screen.
pub fn spawn(commands: &mut Commands) {
    let head = page_head(children![
        (Holder::Tabs, line(Role::Heading)),
        (Words::Status, page_status(""))
    ]);
    let foot = page_foot(children![
        (Press::Close, back("Close")),
        (Holder::Legend, legend::room())
    ]);
    commands.spawn((DespawnOnExit(Workshop::Open), page(head, body(), foot)));
}
