//! The three columns of each tab of the screen, empty: on the Pack tab the list of the pack, the
//! centre with the worn row, the grid and the hotbar, and the details of the chosen slot; on the
//! Craft tab, which the Recipes guide shares, the recipes, the chosen recipe large and what it
//! gives with its buttons. `view` frames them; `paint` fills the holders.

use bevy::prelude::*;

use super::bench::Pane;
use super::view::{
    CENTRE_LEAST, DETAIL, DETAIL_LEAST, Finder, Holder, LIST, LIST_LEAST, Narrowed, RECIPE_LEAST,
    SEARCH_CAP, cells, columns, count_and_sort, group, panel,
};
use crate::ui::{Line, Role, TextField, caps, column, scroll_area, search_field, spacer, theme};

/// Returns the node of the row the tabs over a list wrap in.
pub(super) fn pill_row() -> Node {
    Node {
        width: percent(100),
        flex_shrink: 0.0,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(theme::S2),
        row_gap: px(theme::S2),
        ..default()
    }
}

/// Returns the list of the Pack tab: the group tabs, the search field and the rows, which alone
/// scroll.
fn pack_list() -> impl Bundle {
    let search = search_field(0, TextField::new("Search", SEARCH_CAP));
    let body = (Holder::Rows, column(percent(100), 0.0));
    let parts = children![
        (Holder::Groups, pill_row()),
        (Finder, search),
        scroll_area(children![body])
    ];
    (Narrowed, panel(Some(LIST), LIST_LEAST, parts))
}

/// Returns the list of the Craft tab: the category tabs and the recipes, which alone scroll.
fn recipe_list() -> impl Bundle {
    let body = (Holder::Recipes, column(percent(100), 0.0));
    panel(
        Some(LIST),
        LIST_LEAST,
        children![
            (Holder::Categories, column(percent(100), theme::S2)),
            scroll_area(children![body])
        ],
    )
}

/// Returns a heading line of the centre in spaced capitals, with `rest` at its right end.
fn heading(name: &str, rest: impl Bundle) -> impl Bundle {
    let node = Node {
        width: percent(100),
        flex_shrink: 0.0,
        ..default()
    };
    (
        node,
        Line(Role::Small),
        children![caps(name), spacer(), rest],
    )
}

/// Returns the centre of the Pack tab: the worn slots, the grid of the pack with Sort and the
/// slots in use over it, which alone scrolls, and the hotbar.
fn centre() -> impl Bundle {
    let grid = (Holder::List, column(auto(), 0.0));
    panel(
        None,
        CENTRE_LEAST,
        children![
            group(children![heading("Worn", ()), cells(Holder::Worn)], false),
            group(
                children![
                    heading("Pack", count_and_sort()),
                    scroll_area(children![grid])
                ],
                true
            ),
            group(
                children![heading("Hotbar", ()), cells(Holder::Slots)],
                false
            ),
        ],
    )
}

/// Returns the detail panel of a tab: what `facts` shows, which scrolls, over what `deeds` shows.
fn detail(facts: Holder, deeds: Holder) -> impl Bundle {
    let foot = Node {
        width: percent(100),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S2),
        ..default()
    };
    let facts = (facts, column(percent(100), theme::S2));
    panel(
        Some(DETAIL),
        DETAIL_LEAST,
        children![scroll_area(children![facts]), (deeds, foot)],
    )
}

/// Returns the columns of the Pack tab.
pub(super) fn pack_tab() -> impl Bundle {
    let list = pack_list();
    let detail = detail(Holder::Detail, Holder::PackDeeds);
    columns(Pane::Pack, children![list, centre(), detail])
}

/// Returns the columns of the Craft tab, which the Recipes guide shares: the recipes, the chosen
/// recipe large, and what it makes with its buttons.
pub(super) fn craft_tab() -> impl Bundle {
    let list = recipe_list();
    let head = Node {
        width: percent(100),
        flex_shrink: 0.0,
        ..default()
    };
    let needs = (Holder::Needs, column(percent(100), theme::S2));
    let centre = panel(
        None,
        RECIPE_LEAST,
        children![(Holder::Recipe, head), scroll_area(children![needs])],
    );
    let foot = Node {
        width: percent(100),
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S2),
        ..default()
    };
    let detail = panel(Some(DETAIL), DETAIL_LEAST, children![(Holder::Craft, foot)]);
    columns(Pane::Craft, children![list, centre, detail])
}
