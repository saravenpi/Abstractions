//! The page of the journey, on the skeleton every full screen shares: the title and the count
//! of the tree in the heading, the picture beside the card in the content, and the close action
//! with the legend of the keys in the footer. `paint` fills what changes.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use super::Journey;
use super::hands::{HIDE, RESET};
use super::paint::{Middle, Side, Tallies, Tally};
use super::shape::card_shape;
use crate::ui::{
    HINT_GAP, KeyLine, KeySlot, Legend, back, bound, key_hint, page, page_body, page_foot,
    page_head, page_status, page_title, theme,
};

/// Marks the frame of the picture: the pointer drags the picture inside it.
#[derive(Component)]
pub struct Picture;

/// Marks the close action of the footer.
#[derive(Component)]
pub struct Close;

/// The frame of the picture, which clips it, with the point the picture hangs from in its
/// middle.
fn picture() -> impl Bundle {
    let frame = Node {
        flex_grow: 1.0,
        min_height: px(0),
        overflow: Overflow::clip(),
        ..default()
    };
    let middle = Node {
        position_type: PositionType::Absolute,
        left: percent(50),
        top: percent(50),
        width: px(0),
        height: px(0),
        ..default()
    };
    (
        Picture,
        RelativeCursorPosition::default(),
        frame,
        children![(Middle, middle)],
    )
}

/// The left of the content: the line of counts over the picture.
fn tree() -> impl Bundle {
    let column = Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_width: px(0),
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S3),
        ..default()
    };
    let counts = Node {
        min_height: px(theme::LINE_SMALL),
        flex_shrink: 0.0,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(theme::GUTTER),
        row_gap: px(theme::S1),
        ..default()
    };
    (column, children![(Tallies, counts), picture()])
}

/// The legend of the keys of the screen. The keys that pan and the key that closes follow
/// their bindings.
fn legend() -> impl Bundle {
    let row = Node {
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(HINT_GAP),
        row_gap: px(theme::S1),
        ..default()
    };
    let pan: [KeySlot; 4] = [
        bound(|keys| keys.forward),
        bound(|keys| keys.left),
        bound(|keys| keys.back),
        bound(|keys| keys.right),
    ];
    let zoom: [KeySlot; 2] = [KeyCode::Minus.into(), KeyCode::Equal.into()];
    let pairs = children![
        key_hint("Select", "Arrows"),
        key_hint("Pan", KeyLine::new("{} {} {} {} or drag", pan)),
        key_hint("Zoom", KeyLine::new("{} {} or wheel", zoom)),
        key_hint("Recentre", RESET),
        key_hint("Tracker", HIDE),
        key_hint("Close", KeyLine::new("{}", [bound(|keys| keys.journey)])),
    ];
    (Legend, row, pairs)
}

/// Spawns the page, empty until `paint` draws the picture, the card and the counts.
pub fn spawn(commands: &mut Commands) {
    let head = page_head(children![page_title("Journey"), (Tally, page_status(""))]);
    let body = (
        page_body(FlexDirection::Row),
        children![tree(), (Side, card_shape())],
    );
    let foot = page_foot(children![(Close, back("Close")), legend()]);
    commands.spawn((DespawnOnExit(Journey::Open), page(head, body, foot)));
}
