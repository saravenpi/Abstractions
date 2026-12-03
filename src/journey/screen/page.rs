//! The page of the journey, on the skeleton every full screen shares: the title and the count
//! of the tree in the heading; the goal across the top of the content, the shelf and the panel
//! under it; the close action and the legend of the keys in the footer. Only the list of the
//! shelf and the middle of the panel scroll, each under the pointer only. `paint` fills the
//! holders.

use bevy::prelude::*;

use super::Journey;
use super::shape::{PANEL, SHELF, glass_column};
use crate::ui::{
    HINT_GAP, KeyLine, KeySlot, Legend, back, bound, key_hint, page, page_body, page_foot,
    page_head, page_status, page_title, scroll_area, theme,
};

/// What a holder of the page shows. `paint` fills each again when the view or the journey
/// changes.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holder {
    /// The current quest step across the top.
    Goal,
    /// The tabs of the shelf.
    Tabs,
    /// The list of the shelf, which scrolls.
    List,
    /// The name of the chosen entry, at the top of the panel.
    Head,
    /// What the chosen entry asks and opens, in the middle of the panel, which scrolls.
    Body,
    /// The actions of the panel, pinned at its bottom.
    Foot,
}

/// Marks the count of the whole tree in the heading.
#[derive(Component)]
pub struct Tally;

/// Marks the close action of the footer.
#[derive(Component)]
pub struct Close;

/// The goal across the top: a glass row that never shrinks.
fn goal() -> impl Bundle {
    let node = Node {
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        column_gap: px(theme::S3),
        margin: UiRect::bottom(px(theme::S4)),
        ..default()
    };
    (Holder::Goal, glass_column(node))
}

/// The shelf: the tabs over the list, which alone scrolls.
fn shelf() -> impl Bundle {
    let node = Node {
        width: px(SHELF),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let tabs = Node {
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.0,
        ..default()
    };
    (
        glass_column(node),
        children![(Holder::Tabs, tabs), scroll_area(Holder::List)],
    )
}

/// The panel: the name of the chosen entry at the top, what it asks in the middle, which
/// scrolls when it is long, and the actions pinned at the bottom.
fn panel() -> impl Bundle {
    let node = Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_width: px(0),
        max_width: px(PANEL),
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S3),
        ..default()
    };
    let fixed = || Node {
        width: percent(100),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        ..default()
    };
    (
        glass_column(node),
        children![
            (Holder::Head, fixed()),
            scroll_area(Holder::Body),
            (Holder::Foot, fixed())
        ],
    )
}

/// The shelf and the panel side by side, taking the room under the goal.
fn columns() -> impl Bundle {
    let node = Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(0),
        column_gap: px(theme::GUTTER),
        ..default()
    };
    (node, children![shelf(), panel()])
}

/// The legend of the keys of the screen. The key that closes follows its binding.
fn legend() -> impl Bundle {
    let row = Node {
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(HINT_GAP),
        row_gap: px(theme::S1),
        ..default()
    };
    let choose: [KeySlot; 2] = [KeyCode::ArrowUp.into(), KeyCode::ArrowDown.into()];
    let switch: [KeySlot; 2] = [KeyCode::ArrowLeft.into(), KeyCode::ArrowRight.into()];
    let pairs = children![
        key_hint("Choose", KeyLine::new("{} {}", choose)),
        key_hint("Switch list", KeyLine::new("{} {}", switch)),
        key_hint("Close", KeyLine::new("{}", [bound(|keys| keys.journey)])),
    ];
    (Legend, row, pairs)
}

/// Spawns the page, empty until `paint` fills its holders.
pub fn spawn(commands: &mut Commands) {
    let head = page_head(children![page_title("Journey"), (Tally, page_status(""))]);
    let body = (
        page_body(FlexDirection::Column),
        children![goal(), columns()],
    );
    let foot = page_foot(children![(Close, back("Close")), legend()]);
    commands.spawn((DespawnOnExit(Journey::Open), page(head, body, foot)));
}
