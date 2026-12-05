//! Tests that the Craft tab fits every window from 960 by 540 to 2560 by 1440 at every interface
//! size, on its narrowest columns: each Make button fits the detail panel, which keeps its
//! buttons in view, and the list keeps its category tabs and a row of recipes in view.

use super::catalog_panel::batch_words;
use super::keys::RECIPE_BINDS;
use super::tests_fit::{layouts, panes, wide};
use super::view::{DETAIL_LEAST, LIST_LEAST};
use crate::craft::build::catalog::Category;
use crate::craft::build::station::AWAY;
use crate::settings::{KeyLabels, Keymap};
use crate::ui::{KEY_GAP, KeyLine, Role, theme};

/// Returns how many lines boxes of `widths` take in a row `room` pixels wide that wraps, `gap`
/// pixels apart, and the height of those lines, each `tall` pixels with [`theme::S1`] between.
fn wrapped(widths: &[f32], room: f32, (gap, tall): (f32, f32)) -> (usize, f32) {
    let (mut lines, mut used) = (1, 0.0);
    for width in widths {
        assert!(*width <= room, "a box of {width} in {room}");
        if used > 0.0 && used + gap + width > room {
            (lines, used) = (lines + 1, 0.0);
        }
        used += width + [0.0, gap][usize::from(used > 0.0)];
    }
    (lines, lines as f32 * tall + (lines - 1) as f32 * theme::S1)
}

/// Returns the widths of the three Make buttons of a recipe the pack covers 999 times: padding,
/// the room of the icon, the words, the gap and the name of the key.
fn make_buttons() -> Vec<f32> {
    let (map, labels) = (Keymap::default(), KeyLabels::default());
    let small = Role::Small.size();
    let button = |bind| {
        let (words, _) = batch_words(bind, 999);
        let key = KeyLine::from(bind.code).words(&map, &labels);
        2.0 * theme::INSET
            + theme::ICON
            + theme::S2
            + wide(words.len(), small)
            + KEY_GAP
            + wide(key.len(), small)
    };
    RECIPE_BINDS.iter().map(button).collect()
}

/// The detail panel keeps a line of note and its Make buttons in view, and still has a row of
/// room for what the recipe gives, in every window.
#[test]
fn the_recipe_panel_keeps_its_actions_in_view() {
    for window in layouts() {
        let room = DETAIL_LEAST - 2.0 * theme::S4;
        let (_, buttons) = wrapped(&make_buttons(), room, (theme::S3, theme::ROW_HEIGHT));
        let fixed = theme::ROW_HEIGHT + theme::S2 + buttons;
        let pane = panes(window);
        assert!(
            fixed + theme::LINE_SMALL <= pane,
            "{window}: {fixed} in {pane}"
        );
    }
}

/// The shelf keeps where it makes things, its category pills and the line on the station in
/// view, and still has room for one whole recipe row, in every window.
#[test]
fn the_shelf_keeps_a_row_of_its_list_in_view() {
    let small = Role::Small.size();
    let pills: Vec<f32> = Category::ALL
        .iter()
        .map(|cat| 2.0 * theme::INSET + wide(cat.label().len(), small))
        .collect();
    let room = LIST_LEAST - 2.0 * theme::S4;
    let (_, tall) = wrapped(&pills, room, (theme::S2, theme::ROW_HEIGHT));
    let words = room - 2.0 * theme::INSET - theme::ICON - theme::ICON_GAP;
    let away = (wide(AWAY.len(), small) / words).ceil() * theme::LINE_SMALL;
    let row = 2.0 * theme::S2 + theme::LINE_BODY + theme::LINE_SMALL;
    for window in layouts() {
        let head = theme::LINE_SMALL + theme::S2;
        let fixed = head + tall + theme::S3 + away.max(theme::ROW_HEIGHT);
        let pane = panes(window);
        assert!(fixed + row <= pane, "{window}: {fixed} and a row in {pane}");
    }
}

/// The narrowest detail panel holds the widest Make button with its padding.
#[test]
fn the_widest_make_button_fits_the_panel() {
    let widest = make_buttons().into_iter().fold(0.0, f32::max);
    assert!(DETAIL_LEAST >= widest + 2.0 * theme::S4);
}
