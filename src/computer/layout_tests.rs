//! Tests of the measures of the map screen: the legend of the keys and the grid.

use super::{
    BETWEEN, EDGE, GLYPH, LEGEND_LINES, LINE_CHARS, LIST_ROW, MARGIN, PAD, ROOM, ROW, SECTION_GAP,
    SIDE,
};
use crate::map::{CONTROLS, Mode, legend_keys};
use crate::settings::{KeyLabels, Keymap};
use crate::ui::{HINT_GAP, KEY_GAP, theme};

/// Returns the width in pixels of one hint of the legend: its label, the gap and its keys, each
/// key in a keycap padded on both sides, the keys and the words that join them a small gap
/// apart.
fn hint((words, key): (&str, &str)) -> f32 {
    let piece = |said: &str| {
        let pad = [2.0 * theme::S2, 0.0][usize::from(said == "or")];
        said.chars().count() as f32 * GLYPH + pad
    };
    let keys: Vec<f32> = key.split_whitespace().map(piece).collect();
    let gaps = keys.len().saturating_sub(1) as f32 * theme::S1;
    words.chars().count() as f32 * GLYPH + KEY_GAP + keys.iter().sum::<f32>() + gaps
}

/// Returns how many lines the hints of `legend` take in a row `room` pixels wide that wraps,
/// with the gap of a legend between two hints of one line.
fn lines(legend: &[(&str, &str)], room: f32) -> usize {
    let (mut count, mut used) = (1, 0.0);
    for width in legend.iter().copied().map(hint) {
        if used > 0.0 && used + HINT_GAP + width > room {
            (count, used) = (count + 1, width);
        } else {
            used += [0.0, HINT_GAP][usize::from(used > 0.0)] + width;
        }
    }
    count
}

/// The legend of the keys of each view of the map fits the lines the panel keeps for it, under
/// the default bindings, and each hint fits one line.
#[test]
fn the_legend_fits_its_lines() {
    let (map, labels) = (Keymap::default(), KeyLabels::default());
    for mode in [Mode::Space, Mode::Flat, Mode::Planet] {
        let shown = CONTROLS.iter().filter(|control| control.3.contains(&mode));
        let said: Vec<(&str, String)> = shown
            .map(|control| (control.0, legend_keys(control).words(&map, &labels)))
            .collect();
        let pairs: Vec<(&str, &str)> = said
            .iter()
            .map(|(words, key)| (*words, key.as_str()))
            .collect();
        assert!(lines(&pairs, ROOM) <= LEGEND_LINES, "{mode:?}: {pairs:?}");
        assert!(pairs.iter().all(|pair| hint(*pair) <= ROOM));
    }
    assert_eq!(LINE_CHARS, (ROOM / GLYPH) as usize);
}

/// The measures of the screen sit on the grid of four pixels.
#[test]
fn the_measures_sit_on_the_grid() {
    for size in [SIDE, PAD, MARGIN, EDGE, BETWEEN, SECTION_GAP, LIST_ROW, ROW] {
        assert_eq!(size % 4.0, 0.0, "{size}");
    }
}
