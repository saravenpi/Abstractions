//! The legends of the pack screen and of the chest screen: rows of hints, each saying what a key
//! or a gesture of the mouse does, then naming it. The footer of a screen lists every move its
//! keys make and every gesture of the mouse on its cells. An action with a button shows its key
//! on the button, so the legend does not say it again. A key is named as the keyboard layout of
//! the player prints it, and the row wraps to a second line on a narrow window.

use bevy::prelude::*;

use super::bench::Pane;
use super::keys::DROP_KEY;
use crate::craft::build::catalog::Category;
use crate::craft::pack::PICK_KEY;
use crate::ui::{HINT_GAP, KeyLine, Legend, key_hint, theme};

/// One hint of a legend: what a key or a gesture of the mouse does, then the line that names it.
pub type Hint = (&'static str, KeyLine);

/// What the mouse does on the six slots of the hotbar, on both tabs: the deed, then the gesture.
/// A click takes an item onto the pointer and the next one puts it down; the right button takes
/// half a stack or puts one down.
pub const BAR_MOUSE: [(&str, &str); 4] = [
    ("Take", "Click"),
    ("Move", "Drag"),
    ("Half", "Right drag"),
    ("Split", "Right click"),
];

/// What the mouse does on the cells of the Pack tab: the grid, the hotbar and the worn slots. A
/// click takes an item onto the pointer and the next one puts it down, and a click with Shift
/// sends it across: between the hotbar and the pack, onto the doll or the back where it fits.
pub const PACK_MOUSE: [(&str, &str); 5] = [
    ("Take", "Click"),
    ("Move", "Drag"),
    ("Half", "Right drag"),
    ("Split", "Right click"),
    ("To hotbar", "Shift click"),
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

/// The hint under an empty state that says to go and gather: the key that breaks stone off a
/// rock, chops a tree and digs the ground, in line with the words of the empty state.
pub fn gather() -> impl Bundle {
    let node = Node {
        padding: UiRect::left(px(theme::INSET + theme::ICON + theme::ICON_GAP)),
        ..default()
    };
    let hints: Vec<Hint> = vec![("Break, chop or dig", PICK_KEY.into())];
    (node, children![row(hints)])
}

/// Returns the hints of the gestures of `mouse`, each a deed and the gesture that does it.
pub fn gestures(mouse: &[(&'static str, &'static str)]) -> Vec<Hint> {
    let hint = |(words, gesture): &(&'static str, &'static str)| (*words, KeyLine::from(*gesture));
    mouse.iter().map(hint).collect()
}

/// Returns the moves the keys make in `pane`, as its legend shows them: Tab to the next tab, the
/// arrows, the number keys of the hotbar, and in the pack Shift with the drop key. On Craft the
/// arrows choose an intent and a tool under the Tools `category`, a category and a recipe under
/// any other; on the guide always a category and a recipe.
fn moves(pane: Pane, category: Category) -> Vec<Hint> {
    let pair = |one: KeyCode, other: KeyCode| KeyLine::new("{} {}", [one.into(), other.into()]);
    let tab = |to: &'static str| (to, KeyLine::from(KeyCode::Tab));
    let digits = [KeyCode::Digit1.into(), KeyCode::Digit6.into()];
    let slot = ("Slot", KeyLine::new("{}-{}", digits));
    let sides = pair(KeyCode::ArrowLeft, KeyCode::ArrowRight);
    let rows = pair(KeyCode::ArrowUp, KeyCode::ArrowDown);
    let half = KeyLine::new("Shift {}", [DROP_KEY.into()]);
    match (pane, category) {
        (Pane::Pack, _) => {
            let arrows = ("Pick", KeyLine::from("Arrows"));
            vec![tab("Craft"), arrows, slot, ("Drop half", half)]
        }
        (Pane::Craft, Category::Tools) => {
            vec![tab("Recipes"), ("Intent", sides), ("Tool", rows), slot]
        }
        (Pane::Craft, _) => {
            vec![tab("Recipes"), ("Category", sides), ("Recipe", rows), slot]
        }
        (Pane::Recipes, _) => {
            vec![tab("Pack"), ("Category", sides), ("Recipe", rows), slot]
        }
    }
}

/// Returns the legend of `pane`: the moves of its keys, then what the mouse does on its cells.
/// Craft and the guide have the cells of the hotbar only.
pub fn of(pane: Pane, category: Category) -> Vec<Hint> {
    let mouse = match pane {
        Pane::Pack => &PACK_MOUSE[..],
        Pane::Craft | Pane::Recipes => &BAR_MOUSE[..],
    };
    let keys = moves(pane, category).into_iter();
    keys.chain(gestures(mouse)).collect()
}
