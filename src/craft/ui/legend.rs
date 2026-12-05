//! The quiet line of keys at the bottom of the pack screen and of the chest screen. It names at
//! most [`MOST`] gestures, only those no click shows: what a drag does on the cells and the keys
//! that move through a list. Every other action is a button with its key on it.

use bevy::prelude::*;

use super::bench::Pane;
use crate::ui::{HINT_GAP, KeyLine, Legend, key_hint, theme};

/// One hint of a legend: what a key or a gesture of the mouse does, then the line that names it.
pub type Hint = (&'static str, KeyLine);

/// Most hints a line of keys names.
pub const MOST: usize = 3;

/// What the mouse does on the cells of the Pack tab that no button shows: a drag moves an item,
/// a drag with the right button half a stack, and a click with Shift sends it across.
pub const PACK_MOUSE: [(&str, &str); MOST] = [
    ("Move", "Drag"),
    ("Half", "Right drag"),
    ("Quick move", "Shift click"),
];

/// A row of hints that wraps: each of `hints` says what a key or a gesture of the mouse does, then
/// names it. A key is named as the keyboard layout of the player prints it.
pub fn row(hints: Vec<Hint>) -> impl Bundle {
    let row = Node {
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(HINT_GAP),
        row_gap: px(theme::S1),
        ..default()
    };
    let pairs = hints.into_iter().map(|(words, key)| key_hint(words, key));
    (Legend, row, Children::spawn(SpawnIter(pairs)))
}

/// Returns the room of a legend in the footer of a page: the width the footer has left, as a
/// column, so the row in it is as wide as the room and wraps inside it.
pub fn room() -> Node {
    Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_width: px(0),
        flex_direction: FlexDirection::Column,
        ..default()
    }
}

/// The hint under an empty state that says to go and gather: the left mouse button held breaks
/// stone off a rock, chops a tree and digs the ground, in line with the words of the empty state.
pub fn gather() -> impl Bundle {
    let node = Node {
        padding: UiRect::left(px(theme::INSET + theme::ICON + theme::ICON_GAP)),
        ..default()
    };
    let hints: Vec<Hint> = vec![("Break, chop or dig", KeyLine::from("Hold left mouse"))];
    (node, children![row(hints)])
}

/// Returns the hints of the gestures of `mouse`, each a deed and the gesture that does it.
pub fn gestures(mouse: &[(&'static str, &'static str)]) -> Vec<Hint> {
    let hint = |(words, gesture): &(&'static str, &'static str)| (*words, KeyLine::from(*gesture));
    mouse.iter().map(hint).collect()
}

/// Returns the line of keys of `pane`: on the Pack tab the gestures of the mouse on its cells,
/// on Craft and on the guide the arrows that move through the categories and the recipes.
pub fn of(pane: Pane) -> Vec<Hint> {
    let pair = |one: KeyCode, other: KeyCode| KeyLine::new("{} {}", [one.into(), other.into()]);
    match pane {
        Pane::Pack => gestures(&PACK_MOUSE),
        Pane::Craft | Pane::Recipes => vec![
            ("Recipe", pair(KeyCode::ArrowUp, KeyCode::ArrowDown)),
            ("Category", pair(KeyCode::ArrowLeft, KeyCode::ArrowRight)),
            ("Next tab", KeyLine::from(KeyCode::Tab)),
        ],
    }
}
