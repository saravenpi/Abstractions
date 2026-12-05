//! Tests of the keys under the map: at most three, each for what no button does, and the line
//! fits under the columns.

use super::{MOST, controls};
use crate::map::screen::measure::REFERENCE;
use crate::settings::{KeyLabels, Keymap};
use crate::ui::{HINT_GAP, KEY_GAP, Role};

/// The line shows three hints at most: panning, zooming and Go, the keys no button of the
/// screen shows. Opening, going back, the levels, the search and closing are buttons, tabs or
/// Esc, and are not on the line.
#[test]
fn the_line_names_three_keys_at_most() {
    let (map, labels) = (Keymap::default(), KeyLabels::default());
    let said: Vec<(&str, String)> = controls()
        .into_iter()
        .map(|(words, key)| (words, key.words(&map, &labels)))
        .collect();
    assert!(said.len() <= MOST && MOST == 3);
    let names: Vec<&str> = said.iter().map(|(words, _)| *words).collect();
    assert_eq!(names, ["Pan", "Zoom", "Go"]);
    assert!(said.iter().all(|(_, key)| !key.is_empty()));
    assert_eq!(said[0].1, "WASD");
    let gone = ["Select", "Level", "Open", "Back", "Close", "Pin there"];
    assert!(names.iter().all(|name| !gone.contains(name)));
}

/// The three hints fit one line across the screen at the reference window.
#[test]
fn the_line_fits_one_line() {
    let (map, labels) = (Keymap::default(), KeyLabels::default());
    let glyph = Role::Small.glyph();
    let wide: f32 = controls()
        .iter()
        .map(|(words, key)| {
            let chars = words.chars().count() + key.words(&map, &labels).chars().count();
            chars as f32 * glyph + KEY_GAP + 4.0 * crate::ui::theme::S2
        })
        .sum();
    let room = REFERENCE.x - 2.0 * crate::ui::theme::EDGE;
    assert!(wide + 2.0 * HINT_GAP <= room, "{wide} px");
}
