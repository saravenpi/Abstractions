//! Tests that the screen fits every window from 960 by 540 to 2560 by 1440 at every interface
//! size: the bar on top holds the tabs, the load and Close, the line of keys holds its hints on
//! one line, and the columns keep room for what they never scroll. `tests_blocks` checks the
//! widths of the columns of the Pack tab, `tests_catalog_fit` those of the Craft tab.

use bevy::math::Vec2;

use super::bench::Pane;
use super::grid::CELL;
use super::legend::of;
use super::load::LOAD_METER;
use super::tiles::{TAB_PANES, tab_name};
use super::view::APART;
use crate::settings::{InterfaceSize, KeyLabels, Keymap};
use crate::ui::{HINT_GAP, KEY_GAP, Role, theme, ui_scale};

/// Returns the width in pixels of `chars` glyphs of text of `size`.
pub(super) fn wide(chars: usize, size: f32) -> f32 {
    chars as f32 * size * theme::GLYPH_ASPECT
}

/// Every window and interface size the game supports, as the logical size it lays out at.
pub(super) fn layouts() -> Vec<Vec2> {
    let windows = [
        Vec2::new(960.0, 540.0),
        Vec2::new(1280.0, 720.0),
        Vec2::new(1920.0, 1080.0),
        Vec2::new(2560.0, 1440.0),
    ];
    let sized = |window: Vec2| InterfaceSize::ALL.map(|size| window / ui_scale(window, size));
    windows.into_iter().flat_map(sized).collect()
}

/// Height inside the padding of a column of the screen in `window`: what the edges, the bar on
/// top, the line of keys and the gaps between them leave.
pub(super) fn panes(window: Vec2) -> f32 {
    let bands = theme::ROW_HEIGHT + theme::LINE_SMALL + 2.0 * APART;
    window.y - 2.0 * theme::EDGE - bands - 2.0 * theme::S4
}

/// Returns the width of a pill with an icon and `chars` characters of small text.
fn pill(chars: usize) -> f32 {
    2.0 * theme::S3 + theme::ICON + KEY_GAP + wide(chars, Role::Small.size())
}

/// Returns the width the bar on top needs: the three tabs, the load at its longest with its
/// meter, and Close.
fn bar_needs() -> f32 {
    let tabs: f32 = TAB_PANES
        .iter()
        .map(|pane| 2.0 * theme::S3 + wide(tab_name(*pane).len(), Role::Small.size()))
        .sum();
    let load = wide("Too heavy: 250.0 of 245.2 kg".len(), Role::Small.size()) + LOAD_METER;
    tabs + load + pill(5) + 5.0 * theme::S2
}

/// The bar on top holds the tabs, the load and Close on every window.
#[test]
fn the_bar_fits_every_width() {
    for window in layouts() {
        let inner = window.x - 2.0 * theme::EDGE;
        assert!(bar_needs() <= inner, "{window}: {} > {inner}", bar_needs());
    }
}

/// The line of keys of every tab holds its hints on one line.
#[test]
fn the_line_of_keys_fits_one_line() {
    let (map, labels) = (Keymap::default(), KeyLabels::default());
    for window in layouts() {
        let inner = window.x - 2.0 * theme::EDGE;
        for pane in [Pane::Pack, Pane::Craft, Pane::Recipes] {
            let said = of(pane);
            let hints = said.iter().map(|(words, key)| {
                let chars = words.len() + key.words(&map, &labels).len();
                wide(chars, Role::Small.size()) + KEY_GAP + HINT_GAP
            });
            let line: f32 = hints.sum();
            assert!(line <= inner, "{window}: {pane:?}");
        }
    }
}

/// The centre of the Pack tab keeps the worn row, the hotbar and the three headings in view with
/// at least one row of the grid between them, which scrolls. A heading stands close over its row,
/// and the three groups stand apart.
#[test]
fn the_pack_centre_fits_every_height() {
    let heads = 2.0 * theme::LINE_SMALL + theme::ROW_HEIGHT;
    let fixed = heads + 2.0 * CELL + 3.0 * theme::S2 + 2.0 * theme::S3;
    for window in layouts() {
        assert!(fixed + CELL <= panes(window), "{window}");
    }
}
