//! The skeleton of the open screen over the blurred game, built as the map screen is: a bar of
//! tabs on top, three frosted columns under it, and one quiet line of keys at the bottom. Each
//! tab has its own three columns; only those of the open tab show. `paint` fills the holders.
//!
//! ```text
//! [Pack] [Craft by hand] [Recipes] Tab        Carried 12.4 of 29.7 kg [###-]  [Close Esc]
//! +- list --------------+  +- centre -----------------+  +- detail ---------------+
//! | [All][Tools][Arms]  |  | WORN                     |  | (picture)              |
//! | [Search          ]  |  | [Hd][Ch][Lg][Bt] [Back]  |  | Stone pickaxe          |
//! | TOOLS               |  | PACK          12 / 24    |  | Tool, pack slot 3      |
//! | > Stone pickaxe 80% |  | [ ][ ][ ][ ][ ][ ]       |  | Condition [####-] 80%  |
//! | MATERIALS           |  | ...                      |  |                        |
//! |   Basalt       x12  |  | HOTBAR                   |  | [Hold Enter] [Drop Q]  |
//! |                     |  | [1][2][3][4][5][6]       |  |                        |
//! +---------------------+  +--------------------------+  +------------------------+
//! Move  Drag      Half  Right drag      To hotbar  Shift click
//! ```
//!
//! The search field is spawned here once, never filled again, so typing in it keeps the focus
//! while the list under it is written again.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::Workshop;
use super::bench::Pane;
use super::click::Press;
use super::grid::{GAP, GRID};
use super::view_tabs::{craft_tab, pack_tab};
use crate::ui::{
    Blurred, Icon, Role, Skin, label, page_frame, panel_node, pointer_button, spacer, theme,
};

/// Width of the list on the left of each tab, as on the map.
pub const LIST: f32 = 304.0;

/// Width of the detail panel on the right of each tab, as on the map.
pub const DETAIL: f32 = 400.0;

/// Space between two columns and between two bands, as on the map.
pub const APART: f32 = theme::S4;

/// Narrowest the list grows on a narrow window, so the centre keeps room for the grid.
pub const LIST_LEAST: f32 = 232.0;

/// Narrowest the detail panel grows on a narrow window: a bar of the details still fits.
pub const DETAIL_LEAST: f32 = 312.0;

/// Narrowest the centre of the Pack tab grows: the grid of the pack inside the padding of a panel.
pub const CENTRE_LEAST: f32 = GRID + 2.0 * theme::S4;

/// Narrowest the centre of the Craft tab grows: the chosen recipe and what it needs.
pub const RECIPE_LEAST: f32 = 232.0;

/// Narrowest window, in logical pixels, that shows the list of the Pack tab. Under it the three
/// columns do not fit, the list hides and the grid, its twin, is the list.
pub const LIST_ROOM: f32 = 2.0 * (theme::EDGE + APART) + LIST_LEAST + DETAIL_LEAST + CENTRE_LEAST;

/// Most characters a search takes.
pub const SEARCH_CAP: usize = 24;

/// Marks the columns of a tab: only those of the open tab show.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tabbed(pub Pane);

/// Marks the list of the Pack tab, which hides on a window narrower than [`LIST_ROOM`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Narrowed;

/// Marks the search field over the list of the pack.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Finder;

/// The holders `paint` fills again when what they show changes.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holder {
    /// The tabs of the screen in the bar on top.
    Tabs,
    /// The load the robot carries, in words and on a meter, in the bar on top.
    Load,
    /// The group tabs over the list of the pack.
    Groups,
    /// The rows of the list of the pack.
    Rows,
    /// The armour slots and the backpack slot, in one row over the grid.
    Worn,
    /// The grid of the pack, as many slots as it has.
    List,
    /// The six hotbar slots under the grid.
    Slots,
    /// The details of the chosen slot, or of the robot when none is chosen.
    Detail,
    /// The buttons of the details of the pack and the note under them.
    PackDeeds,
    /// The category tabs over the list of recipes.
    Categories,
    /// The rows of the list of recipes.
    Recipes,
    /// The name, the summary and the turning model of the chosen recipe, in the centre.
    Recipe,
    /// The ore and the ingredients the chosen recipe needs, in the centre, which scrolls.
    Needs,
    /// What the chosen recipe makes, in the detail panel, which scrolls.
    Makes,
    /// The note and the buttons on the chosen recipe, in the detail panel.
    Craft,
    /// The keys of the open tab, at the bottom.
    Legend,
}

/// Marks the slots in use of the pack, over the grid, which `paint` writes again.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Count;

/// Returns the node of a band of the screen `height` pixels high, or as high as the room left.
pub fn band(height: Option<f32>) -> Node {
    Node {
        width: percent(100),
        height: height.map_or(auto(), px),
        flex_grow: f32::from(u8::from(height.is_none())),
        flex_basis: [auto(), px(0)][usize::from(height.is_none())],
        min_height: px(0),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        column_gap: px(theme::S2),
        ..default()
    }
}

/// Returns a frosted column of a tab, `width` pixels wide or as wide as the room left. A column
/// of a set width gives way on a narrow window down to `least`, so the centre keeps `CENTRE_LEAST`.
pub fn panel(width: Option<f32>, least: f32, parts: impl Bundle) -> impl Bundle {
    let node = Node {
        flex_shrink: f32::from(u8::from(width.is_some())),
        min_width: px(least),
        ..panel_node(width)
    };
    (node, BackgroundColor(theme::PANEL), parts)
}

/// Returns the columns of `pane`, hidden until `paint` shows the open tab.
pub(super) fn columns(pane: Pane, parts: impl Bundle) -> impl Bundle {
    let node = Node {
        display: Display::None,
        height: percent(100),
        align_items: AlignItems::Stretch,
        column_gap: px(APART),
        ..band(None)
    };
    (Tabbed(pane), node, parts)
}

/// Returns a row of cells of the centre that `paint` fills under `holder`: the worn slots or the
/// hotbar.
pub(super) fn cells(holder: Holder) -> impl Bundle {
    let node = Node {
        flex_shrink: 0.0,
        column_gap: px(GAP),
        ..default()
    };
    (holder, node)
}

/// Returns a heading and what it heads in `parts`, close together and as wide as the grid, in
/// the middle of the centre; one that `grows` takes the height the others leave.
pub(super) fn group(parts: impl Bundle, grows: bool) -> impl Bundle {
    let node = Node {
        width: px(GRID),
        align_self: AlignSelf::Center,
        flex_direction: FlexDirection::Column,
        flex_grow: f32::from(u8::from(grows)),
        flex_shrink: f32::from(u8::from(grows)),
        flex_basis: [auto(), px(0)][usize::from(grows)],
        min_height: px(0),
        row_gap: px(theme::S2),
        ..default()
    };
    (node, parts)
}

/// Hides the list of the Pack tab while the window is narrower than [`LIST_ROOM`].
pub(super) fn fit_list(
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Option<Res<UiScale>>,
    mut lists: Query<&mut Node, With<Narrowed>>,
) {
    let scale = scale.map_or(1.0, |scale| scale.0);
    let shown = window.width() / scale >= LIST_ROOM;
    let display = [Display::None, Display::Flex][usize::from(shown)];
    for mut node in &mut lists {
        if node.display != display {
            node.display = display;
        }
    }
}

/// Returns the right side of the heading over the grid: the slots in use, then Sort.
pub(super) fn count_and_sort() -> impl Bundle {
    let side = Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::S3),
        ..default()
    };
    let sort = (
        Press::SortPack,
        pointer_button(Icon::Shuffle, "Sort", Skin::Glass),
    );
    let count = (Count, label("", Role::Small, theme::TEXT_2));
    (side, children![count, sort])
}

/// Spawns the empty screen.
pub fn spawn(commands: &mut Commands) {
    let close = (
        Press::Close,
        pointer_button(Icon::Close, "Close", Skin::Glass),
    );
    let row = || Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::S2),
        ..default()
    };
    let bar = (
        band(Some(theme::ROW_HEIGHT)),
        children![
            (Holder::Tabs, row()),
            spacer(),
            (Holder::Load, row()),
            close
        ],
    );
    let middle = Node {
        margin: UiRect::vertical(px(APART)),
        ..band(None)
    };
    let keys = (Holder::Legend, band(Some(theme::LINE_SMALL)));
    commands.spawn((
        DespawnOnExit(Workshop::Open),
        page_frame(theme::SCRIM),
        Blurred,
        children![bar, (middle, children![pack_tab(), craft_tab()]), keys],
    ));
}
