//! Tests that the recipe catalog fits every window from 960 by 540 to 2560 by 1440 at every
//! interface size: the shelf and the panel sit side by side inside the width, each Make button
//! fits the panel, and the fixed parts of the shelf and of the panel leave a row of room to the
//! part that scrolls, with the buttons wrapped to as many lines as they take.

use bevy::math::Vec2;

use super::bench::Pane;
use super::catalog_panel::batch_words;
use super::catalog_view::{PANEL, SHELF};
use super::keys::RECIPE_BINDS;
use super::tests_fit::{layouts, panes, wide};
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

/// Returns the width of the recipe panel in `window`: what the shelf leaves, up to [`PANEL`].
fn panel_width(window: Vec2) -> f32 {
    (window.x - 2.0 * theme::EDGE - SHELF - theme::GUTTER).min(PANEL)
}

/// The panel keeps its name, a line of note and its Make buttons in view, and still has a row
/// of room for what the recipe needs, in every window.
#[test]
fn the_recipe_panel_keeps_its_actions_in_view() {
    for window in layouts() {
        let room = panel_width(window) - 2.0 * theme::S4;
        let (_, buttons) = wrapped(&make_buttons(), room, (theme::S3, theme::ROW_HEIGHT));
        let head = 56.0;
        let foot = theme::ROW_HEIGHT + theme::S2 + buttons;
        let fixed = 2.0 * theme::S4 + head + 2.0 * theme::S2 + foot;
        let pane = panes(window, Pane::Craft).min(panes(window, Pane::Recipes));
        assert!(
            fixed + theme::LINE_SMALL <= pane,
            "{window}: {fixed} in {pane}"
        );
    }
}

/// The shelf keeps its category pills and the line on the station in view, and still has room
/// for one whole recipe row, in every window.
#[test]
fn the_shelf_keeps_a_row_of_its_list_in_view() {
    let small = Role::Small.size();
    let pills: Vec<f32> = Category::ALL
        .iter()
        .map(|cat| 2.0 * theme::INSET + wide(cat.label().len(), small))
        .collect();
    let room = SHELF - 2.0 * theme::S4;
    let (_, tall) = wrapped(&pills, room, (theme::S2, theme::ROW_HEIGHT));
    let words = room - 2.0 * theme::INSET - theme::ICON - theme::ICON_GAP;
    let away = (wide(AWAY.len(), small) / words).ceil() * theme::LINE_SMALL;
    let row = 2.0 * theme::S2 + theme::LINE_BODY + theme::LINE_SMALL;
    for window in layouts() {
        let fixed = 2.0 * theme::S4 + tall + theme::S3 + away.max(theme::ROW_HEIGHT);
        let pane = panes(window, Pane::Craft).min(panes(window, Pane::Recipes));
        assert!(fixed + row <= pane, "{window}: {fixed} and a row in {pane}");
    }
}

/// The shelf and the panel sit side by side inside every window, the panel no narrower than
/// its widest Make button with its padding.
#[test]
fn the_shelf_and_the_panel_fit_every_width() {
    let widest = make_buttons().into_iter().fold(0.0, f32::max);
    for window in layouts() {
        let panel = panel_width(window);
        assert!(panel >= widest + 2.0 * theme::S4, "{window}: panel {panel}");
    }
}
