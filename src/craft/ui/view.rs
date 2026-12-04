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
//! Hold Enter   Sort S   Drop Q
//!                               [1 ][2 ][3 ][4 ][5 ][6 ]
//!                               [==]
//! Close Esc      Craft Tab   Pick Arrows   Slot 1-6   Drop stack Ctrl Q   Take Click
//!                Move Drag   Half Right drag   Split Right click   To hotbar Shift click
//! ```
//!
//! The hotbar is a row of the same cells as the grid, right under it, each with its number key,
//! the held one marked along its foot. The legend names every move of the keys and every gesture
//! of the mouse that has no button, and wraps to a second line when the window is narrow.
//!
//! The Craft tab shows the recipe catalog of `catalog_view` in place of the three blocks of the
//! pack: every tool and weapon is a recipe of it. The Recipes guide is drawn on the same catalog,
//! read only.

use bevy::prelude::*;

use super::Workshop;
use super::bench::Pane;
use super::blocks::{APART, pack_pane};
use super::catalog_view::catalog_view;
use super::click::Press;
use super::figure::FIGURE;
use super::grid::{CELL, GAP};
use super::legend;
use crate::ui::{Role, back, line, page, page_body, page_foot, page_head, page_status, theme};

/// Marks the pane of a tab: only the pane of the open tab shows.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tabbed(pub Pane);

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
    /// The crafting category pills, over the recipe list.
    Categories,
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
}

/// Returns the pane of the Craft tab: the recipe catalog. It shows on Craft and on the Recipes
/// guide.
fn workshop_pane() -> impl Bundle {
    let node = Node {
        display: Display::None,
        flex_grow: 1.0,
        min_width: px(0),
        min_height: px(0),
        flex_direction: FlexDirection::Column,
        ..default()
    };
    (Tabbed(Pane::Craft), node, children![catalog_view()])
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
