//! Tests that the screen fits every window from 960 by 540 to 2560 by 1440 at every interface
//! size: the zones of the page, the hotbar, the fixed parts of each tab and one whole tool card
//! stack inside the height, and the tabs, each pane, the intent tiles, the line on the intent, a
//! card and the hotbar slots sit inside the width. The legend of the footer wraps, to two lines
//! at most, and the panes still fit under it. The lists scroll inside what is left.

use bevy::math::Vec2;

use super::bench::{INTENTS, Pane};
use super::blocks::{APART, DETAIL, PACK};
use super::cards::WORDS;
use super::detail::BAR_LABEL;
use super::figure::FIGURE;
use super::glyph::{CARD, ROW};
use super::grid::{CELL, GAP};
use super::intent;
use super::legend::{Hint, of};
use super::load::LOAD_METER;
use super::rows::{FACT, NAME as ROW_NAME, WEAR};
use super::tiles::{TAB_NAMES, craft_place};
use crate::craft::build::catalog::Category;
use crate::craft::build::station::Station;
use crate::settings::{InterfaceSize, KeyLabels, Keymap};
use crate::ui::{HINT_GAP, KEY_GAP, PAGE_FOOT, PAGE_HEAD, Role, STAT_METER, theme, ui_scale};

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

/// Returns the lines the legend `hints` takes in the footer of `window`, beside Close and its
/// key: a hint that does not fit the end of a line starts the next one.
fn legend_lines(hints: &[Hint], window: Vec2) -> usize {
    let close = 2.0 * theme::INSET + theme::ICON + theme::ICON_GAP + wide(8, Role::Small.size());
    let room = window.x - 2.0 * theme::EDGE - close - KEY_GAP - theme::GUTTER;
    let (map, labels) = (Keymap::default(), KeyLabels::default());
    let (mut lines, mut used) = (1, 0.0);
    for (words, key) in hints {
        let chars = words.len() + key.words(&map, &labels).len();
        let hint = wide(chars, Role::Small.size()) + KEY_GAP;
        if used > 0.0 && used + HINT_GAP + hint > room {
            (lines, used) = (lines + 1, 0.0);
        }
        assert!(hint <= room, "{window}: {words} is wider than the footer");
        used += hint + [0.0, HINT_GAP][usize::from(used > 0.0)];
    }
    lines
}

/// Height of the content zone the panes of `pane` keep in `window` once the hotbar is under
/// them, and the footer with every line of its legend. The legend, with every key and every
/// gesture of the mouse, takes two lines at most.
pub(super) fn panes(window: Vec2, pane: Pane) -> f32 {
    let lines = [Category::Tools, Category::All]
        .map(|category| legend_lines(&of(pane, category), window))
        .into_iter()
        .fold(1, usize::max);
    assert!(
        lines <= 2,
        "{window}: the legend of {pane:?} takes {lines} lines"
    );
    let legend = lines as f32 * theme::LINE_SMALL + (lines - 1) as f32 * theme::S1;
    let foot = PAGE_FOOT - theme::ROW_HEIGHT + legend.max(theme::ROW_HEIGHT);
    window.y - PAGE_HEAD - foot - CELL - theme::S3
}

/// Height of an action bar with its gap above.
const STRIP: f32 = theme::S4 + theme::ROW_HEIGHT;

/// Height of a tool card that is not focused: its padding, its name and its reason.
const RESTING: f32 = 2.0 * theme::S3 + theme::LINE_BODY + theme::LINE_SMALL;

/// On its tab the workshop keeps room for one whole card under its tiles and the line on the
/// intent, above its actions; on its own the pack keeps room for a group title and two rows above
/// its actions. Both hold under a footer whose legend wraps to its second line.
#[test]
fn the_panes_fit_every_height() {
    for window in layouts() {
        let workshop = panes(window, Pane::Craft).min(panes(window, Pane::Recipes));
        let tiles = theme::ROW_TALL + theme::S2 + theme::LINE_SMALL + theme::S3;
        assert!(workshop - tiles - STRIP >= RESTING, "{window}: {workshop}");
        let room = panes(window, Pane::Pack);
        let list = room - STRIP - theme::LINE_SMALL - theme::S2;
        assert!(
            list >= theme::ICON + theme::TITLE_BELOW + 2.0 * theme::ROW_TALL,
            "{window}"
        );
        let detail = 2.0 * theme::S4
            + CARD
            + 2.0 * theme::S2
            + 2.0 * theme::LINE_SMALL
            + 4.0 * theme::LINE_SMALL;
        assert!(detail <= room, "{window}: detail");
    }
}

/// Returns the width the workshop pane needs: the widest of its four intent tiles side by side,
/// the line on an intent and a tool card with its picture and its words.
fn workshop_needs() -> f32 {
    let tile = |one| {
        let words = wide(intent::name(one).len(), Role::Body.size())
            .max(wide(intent::need(one).len(), Role::Small.size()));
        2.0 * theme::INSET + theme::ICON + theme::ICON_GAP + words
    };
    let tiles = INTENTS.into_iter().map(tile).fold(0.0, f32::max) * 4.0 + 3.0 * theme::S2;
    let line = INTENTS
        .into_iter()
        .map(|one| intent::line(one).len())
        .max()
        .unwrap_or(0);
    let card = 2.0 * theme::S3 + CARD + theme::S3 + WORDS;
    tiles
        .max(theme::INSET + wide(line, Role::Small.size()))
        .max(card)
}

/// Returns the width the heading zone needs: the three tabs at the page title size, the longest
/// place of Craft in small words, the Tab key, then the load at its longest.
fn header_needs() -> f32 {
    let tab = |name: &str| 2.0 * theme::INSET + wide(name.len(), Role::Heading.size());
    let names: f32 = TAB_NAMES.iter().map(|&(_, name)| tab(name)).sum();
    let places = [None, Some(Station::Workshop), Some(Station::Workbench)];
    let place = places.map(|at| craft_place(at).len()).into_iter().max();
    let small = wide(place.unwrap_or(0) + 3, Role::Small.size());
    let tabs = names + small + 4.0 * theme::S2;
    let load = "29.7 of 29.7 kg carried, pace 100%";
    tabs + theme::GUTTER + wide(load.len(), Role::Small.size())
}

/// The tabs and the load fit across the heading, the workshop fits the width on its tab, and so
/// do the six hotbar slots under the grid. The footer wraps: `panes` holds its legend to two lines. On the Pack
/// tab the figure of the robot and the grid fit side by side a clear gap apart; `tests_blocks`
/// checks the rest of that tab.
#[test]
fn the_panes_fit_every_width() {
    let row_room = PACK - 2.0 * theme::INSET - ROW - theme::ICON_GAP;
    let load_row = 2.0 * theme::INSET
        + wide("Too heavy: 250.0 of 245.2 kg".len(), Role::Small.size())
        + LOAD_METER
        + theme::S2;
    let detail_row =
        2.0 * theme::S4 + BAR_LABEL + STAT_METER + 2.0 * theme::S2 + wide(9, Role::Small.size());
    for window in layouts() {
        let inner = window.x - 2.0 * theme::EDGE;
        assert!(header_needs() <= inner, "{window}: heading");
        assert!(workshop_needs() <= inner, "{window}: workshop");
        assert!(FIGURE + APART + PACK <= inner, "{window}: pack");
        assert!(
            wide(ROW_NAME, Role::Body.size()) <= row_room,
            "{window}: row name"
        );
        assert!(
            wide(FACT, Role::Small.size()) + theme::S2 + WEAR <= row_room,
            "{window}: row fact"
        );
        assert!(load_row <= PACK, "{window}: load bar");
        assert!(detail_row <= DETAIL, "{window}: detail");
        let slots = FIGURE + APART + 6.0 * CELL + 5.0 * GAP;
        assert!(slots <= inner, "{window}: slots");
    }
}
